"""Verify the menu milestone once. Keep subsequent topic builds separate from releases."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

from deploy import DATA, MAC, ROOT, TYPES, bundle, candidate, git, native_files, require, revision

TAG = "refs/tags/stable"
CACHES = ("cargo", "rustup", "target", "sim", "web-target")


def gh(*args):
    return json.loads(subprocess.check_output(["gh", *args], cwd=ROOT))


def remote(commit):
    lines = git("ls-remote", "origin", "refs/heads/main", TAG, TAG + "^{}")
    refs = {ref: oid for oid, ref in map(str.split, lines.splitlines())}
    require(refs.get("refs/heads/main") == commit, "Remote main changed. Run make sync")
    return refs


def tagged():
    return git("tag", "--list", "stable") == "stable"


def check_tag(refs, commit):
    require(git("cat-file", "-t", TAG) == "tag", "Expected an annotated stable tag")
    require(git("rev-parse", TAG + "^{commit}") == commit, "The existing stable tag is fixed")
    if TAG in refs:
        require(refs[TAG] == git("rev-parse", TAG) and refs.get(TAG + "^{}") == commit,
                "Local and remote stable tags disagree")


def check_run(commit, workflow, jobs):
    runs = gh("run", "list", "--workflow", workflow, "--branch", "main", "--event", "push",
              "--commit", commit, "--limit", "1", "--json", "databaseId")
    require(runs, f"Waiting for {workflow} on {commit}")
    run = gh("run", "view", str(runs[0]["databaseId"]), "--json", "headSha,conclusion,jobs,url")
    green = {job["name"] for job in run["jobs"] if job["conclusion"] == "success"}
    require(run["headSha"] == commit and run["conclusion"] == "success" and jobs <= green,
            f"Check {workflow} at {run['url']}")
    print(run["url"], ", ".join(sorted(jobs)))


def stable(task, pr):
    require(pr.isdecimal(), "Supply PR=number for the merged menu PR")
    commit = revision()
    pull = gh("pr", "view", pr, "--json", "baseRefName,headRefName,mergeCommit,state")
    require(pull["state"] == "MERGED" and pull["baseRefName"] == "main"
            and pull["headRefName"] == "feat/menus" and pull["mergeCommit"]["oid"] == commit,
            "Expected the menu merge commit at main")
    for issue in ("3", "4"):
        require(gh("issue", "view", issue, "--json", "state")["state"] == "CLOSED",
                f"Finish #{issue} before tagging")
    check_run(commit, "core.yml", {"core / make check-core (devcontainer)"})
    check_run(commit, "game.yml", {"native", "browser"})
    candidate(DATA, MAC, commit, git("rev-parse", "HEAD^{tree}"))
    refs = remote(commit)
    require(revision() == commit, "Main changed during checks")
    if not tagged():
        require(TAG not in refs, "Fetch the existing stable tag before proceeding")
        if task == "stable-check":
            print(f"Verified {commit}. No stable tag yet.")
            return
        require(task == "stable-tag", "Use make stable-tag before publishing")
        git("tag", "--annotate", "stable", "--message", f"Flatspell menu milestone (#{pr})", commit)
    check_tag(refs, commit)
    if task == "stable-push" and TAG not in refs:
        git("push", "--no-follow-tags", "origin", f"{TAG}:{TAG}")
        refs = remote(commit)
        require(TAG in refs, "Remote stable tag missing after push")
        check_tag(refs, commit)
    print("Published" if TAG in refs else "Local", "stable", git("rev-parse", TAG), "at", commit)


def location(name):
    require(re.fullmatch("[a-z0-9][a-z0-9-]*", name), "Use NAME=topic with lowercase letters, numbers or hyphens")
    path = Path.home() / ".codex" / "worktrees" / name / "flatspell"
    require(path.resolve() == path, f"Refusing linked destination {path}")
    return path


def caches(path):
    for name in CACHES:
        shared = DATA / name
        shared.mkdir(exist_ok=True)
        link = path / "data" / name
        if link.is_symlink() and link.resolve() == shared:
            continue
        link.symlink_to(shared, target_is_directory=True)


def worktree(name):
    path = location(name)
    require(not path.exists(), f"Existing path {path}")
    commit = revision()
    refs = remote(commit)
    require(TAG in refs and TAG + "^{}" in refs, "Publish the annotated stable tag first")
    if not tagged():
        git("fetch", "origin", "tag", "stable")
    check_tag(refs, refs[TAG + "^{}"])
    git("merge-base", "--is-ancestor", TAG, commit)
    git("worktree", "add", "--no-track", "-b", f"feat/{name}", str(path), "origin/main")
    caches(path)
    print(f"Created feat/{name} at {path}. Attach this directory and run make setup there.")


def adopt(name):
    path = location(name)
    commit = revision()
    tree = git("rev-parse", "HEAD^{tree}")
    require((path / ".git").is_file()
            and git("-C", str(path), "rev-parse", "--path-format=absolute", "--git-common-dir")
            == str(ROOT / ".git")
            and git("-C", str(path), "branch", "--show-current") == f"feat/{name}",
            "Expected a linked Flatspell topic checkout")
    import_files(path / "data", commit, tree)
    print(f"Imported tested files from feat/{name} for {commit}. No deployment performed.")


def import_files(source, commit, tree):
    release = candidate(source, MAC, commit, tree)
    # Move only verified build files into the primary candidate area. No live paths.
    destination = bundle(DATA, MAC)
    if destination.exists():
        require(native_files(destination, MAC).keys() == release["native"].keys(),
                "Package layout changed. Run make deploy to rebuild")
    paths = [destination.relative_to(DATA) / file for file in release["native"]]
    paths += [Path("site") / file for file in TYPES]
    paths += [Path("tested-native.json"), Path("tested-web.json")]
    with tempfile.TemporaryDirectory(dir=DATA) as scratch:
        staged = Path(scratch)
        for item in paths:
            require((DATA / item).resolve() == DATA / item, f"Refusing linked destination {item}")
            (staged / item).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source / item, staged / item)
        candidate(staged, MAC, commit, tree)
        for item in paths:
            (DATA / item).parent.mkdir(parents=True, exist_ok=True)
            os.replace(staged / item, DATA / item)
    candidate(DATA, MAC, commit, tree)


def test():
    """No Git or GitHub operations, real worktrees, or changes to the primary build."""
    from unittest import TestCase
    from unittest.mock import patch
    from deploy import web_files

    check = TestCase()
    commit, tree = "1" * 40, "2" * 40
    with patch(__name__ + ".git", return_value="commit"), check.assertRaises(ValueError):
        check_tag({}, commit)
    with patch(__name__ + ".git", side_effect=["tag", tree]), check.assertRaises(ValueError):
        check_tag({}, commit)
    with patch(__name__ + ".git", side_effect=["tag", commit, tree]), check.assertRaises(ValueError):
        check_tag({TAG: commit, TAG + "^{}": commit}, commit)
    skipped = {"headSha": commit, "conclusion": "success", "url": "fixture",
               "jobs": [{"name": "native", "conclusion": "success"}]}
    with patch(__name__ + ".gh", side_effect=[[{"databaseId": 1}], skipped]), check.assertRaises(ValueError):
        check_run(commit, "game.yml", {"native", "browser"})
    for invalid in ("", "../topic", "feat/topic", "topic/subdir", "-option"):
        with check.assertRaises(ValueError):
            location(invalid)

    with tempfile.TemporaryDirectory(dir=ROOT / "logs") as scratch:
        primary, topic = Path(scratch) / "primary", Path(scratch) / "topic"
        primary.mkdir()
        source = topic / "data"
        source.mkdir(parents=True)
        with patch(__name__ + ".DATA", primary), patch(__name__ + ".MAC", False):
            caches(topic)
            check.assertEqual({p.name for p in source.iterdir() if p.is_symlink()}, set(CACHES))
            app = bundle(source, False)
            app.mkdir(parents=True)
            (app / "flatspell").write_bytes(b"fixture")
            (app / "flatspell").chmod(0o755)
            (app / "OFL.txt").write_bytes(b"fixture")
            site = source / "site"
            site.mkdir()
            for name in TYPES:
                (site / name).write_bytes(b"\0asm\x01\0\0\0" if name.endswith(".wasm") else b"fixture")
            for kind, files in (("native", native_files(app, False)), ("web", web_files(site))):
                (source / f"tested-{kind}.json").write_text(json.dumps({"tree": tree, "files": files}))
            with check.assertRaises(ValueError):
                import_files(source, commit, "unrelated")
            import_files(source, commit, tree)
            check.assertFalse((primary / "live").exists())
            import_files(source, commit, tree)
            (site / "index.html").write_bytes(b"later change")
            with check.assertRaises(ValueError):
                import_files(source, commit, tree)
            check.assertEqual((primary / "site/index.html").read_bytes(), b"fixture")
    print("Passed stable tag, CI, cache and release import checks.")


def main(task):
    if task == "test":
        return test()
    if task == "topic":
        if tagged():
            branch = git("branch", "--show-current")
            require(branch.startswith("feat/") and (ROOT / ".git").is_file()
                    and location(branch[5:]) == ROOT, "Use make worktree NAME=topic from primary")
        return
    require((ROOT / ".git").is_dir(), "Run this target in the primary checkout")
    if task.startswith("stable-"):
        stable(task, os.environ.get("PR", ""))
    elif task == "worktree":
        worktree(os.environ.get("NAME", ""))
    elif task == "adopt-tested":
        adopt(os.environ.get("NAME", ""))
    elif task == "branch":
        require(not tagged(), "Use make worktree NAME=topic after stable")
    else:
        require(task == "primary", "Unknown workflow task")


if __name__ == "__main__":
    try:
        main(sys.argv[1])
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        sys.exit(f"Workflow stopped: {error}")
