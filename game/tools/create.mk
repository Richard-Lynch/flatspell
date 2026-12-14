# Run from the empty parent of a NEW copy. The generated project stores the upstream GitHub URL.
NAME ?= flatspell
export NAME
.PHONY: init
init:
	test -n "$$NAME" && test ! -e "$$NAME"
	uvx copier@9.19.1 copy --vcs-ref v2.1.0 --defaults --data "project_name=$$NAME" --data 'description=Two tiny flatmates cross an enchanted apartment in a Rust and Bevy platformer.' --data 'stacks=[]' gh:Richard-Lynch/template-core "$$NAME"
	$(MAKE) -C "$$NAME" bootstrap ARGS=--local
