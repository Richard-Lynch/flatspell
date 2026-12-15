import { dreamRoom } from "./dream.mjs";

// Scenery is drawn back to front in a 960×270 coordinate system, with y down.
const ink = "#211937";
const gold = "#f5ad69";
const lemon = "#ffeab0";
const repeat = (count, draw) => Array.from({ length: count }, (_, i) => draw(i)).join("");
const paint = id => id.startsWith("#") || id === "none" ? id : `url(#${id})`;
const box = (x, y, w, h, c, radius = 0) =>
    `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${radius}" fill="${paint(c)}"/>`;
const oval = (x, y, a, b, c) =>
    `<ellipse cx="${x}" cy="${y}" rx="${a}" ry="${b}" fill="${paint(c)}"/>`;
const dot = (x, y, radius, c) => oval(x, y, radius, radius, c);
const path = (d, c, edge = "none", weight = 1) =>
    `<path d="${d}" fill="${paint(c)}" stroke="${edge}" stroke-width="${weight}"/>`;
const line = (d, c, width = 1) => path(d, "none", c, width);
const place = (x, y, shapes, angle = 0, scale = 1) =>
    `<g transform="translate(${x} ${y}) rotate(${angle}) scale(${scale})">${shapes}</g>`;
const mirror = shapes => `<g transform="scale(-1 1)">${shapes}</g>`;
const fade = (opacity, shapes) => `<g opacity="${opacity}">${shapes}</g>`;
const cut = (id, shape, art) =>
    `<clipPath id="${id}">${shape}</clipPath><g clip-path="url(#${id})">${art}</g>`;

function ramp(id, ...colors) {
    const radial = id.startsWith("glow");
    const tag = radial ? "radialGradient" : "linearGradient";
    const stops = colors.map((value, i) => {
        const [color, alpha = 1] = value.split("/");
        return `<stop offset="${i / (colors.length - 1)}" stop-color="${color}" stop-opacity="${alpha}"/>`;
    });
    return `<${tag} id="${id}" ${radial ? "" : 'x1="0" y1="0" x2="0" y2="1"'}>${stops.join("")}</${tag}>`;
}

function star(x, y, size, c = lemon) {
    return place(x, y, path("M0 -8Q1 -1 5 0Q1 1 0 8Q-1 1 -5 0Q-1 -1 0 -8", c), 0, size / 8);
}

function light(x, y, size) {
    return dot(x, y, size * 5, "glowAmber") + dot(x, y, size, "#ffca7b") + dot(x, y, size * 0.7, lemon);
}

function fairyLights(startY, spans) {
    let x = -8;
    let y = startY;
    return spans.map(([endX, endY, sag]) => {
        const midX = (x + endX) / 2;
        const midY = (y + endY) / 2 + sag * 2;
        const wire = line(`M${x} ${y}Q${midX} ${midY} ${endX} ${endY}`, "#231b3d", 1.4);
        const count = Math.floor((endX - x) / 20);
        const bulbs = repeat(count, i => {
            const t = (i + 0.5) / count;
            const top = y * (1 - t) + endY * t + 4 * sag * t * (1 - t);
            return place(x + t * (endX - x), top,
                box(-1.4, -0.2, 2.8, 4, ink) + light(0, 4.5, i % 3 === 0 ? 2.4 : 1.8),
                12 * Math.cos(i * 34));
        });
        x = endX;
        y = endY;
        return wire + bulbs;
    }).join("");
}

function vine(x, y, count, scale = 1) {
    const dx = i => 4 * Math.sin(i * 0.93);
    const stem = line("M0 0" + repeat(count, i => `L${dx(i + 1)} ${(i + 1) * 9}`), ink, 1.4);
    const leaves = repeat(count, i => {
        const leaf = path("M0 0Q-2 -8 -8 -6Q-14 -2 0 13Q14 -2 8 -6Q4 -9 0 0", "#22445a", ink)
            + path("M0 0Q-2 -8 -8 -6Q-12 -4 -6 4Q-7 -4 0 0L0 12", "#477e81");
        return place(dx(i + 1), (i + 1) * 9, leaf, i % 2 ? 49 : -48, 1.1 - i / (count * 2));
    });
    return place(x, y, stem + leaves, 0, scale);
}

function nightWindow(x, y, scale, sky) {
    // The three windows share an arched frame, with different crops and skies.
    const arch = "M-80 148V74C-80 -22 80 -22 80 74V148Z";
    const panes = path(arch, ink, ink, 18) + path(arch, "none", "#ad6a78", 12)
        + path(arch, "none", "#57385a", 9) + path(arch, "none", ink, 5);
    const stars = repeat(72, i => {
        const sx = (i * 89.5) % 159 - 80;
        const sy = (i * 71.7) % 106;
        return i % 9 ? dot(sx, sy, i % 3 * 0.25 + 0.35, "#b5e9ff") : star(sx, sy, 3);
    });
    const moon = place(sky === "dusk" ? 36 : -23, 45, dot(0, 0, 47, "glowMoon")
        + path("M9 -17A19 19 0 1 0 18 6A18 18 0 0 1 9 -17Z", "#fff5c9")
        + star(12, -6, 5) + star(5, -14, 2.6) + star(-29, 8, 4));
    const sunrise = dot(-34, 67, 45, "glowMoon") + dot(-34, 67, 15, "#ffe7a7")
        + line("M11 37Q16 37 17 41Q19 36 23 35M36 40Q40 40 41 43Q43 39 45 39M26 53Q30 54 30 56Q32 52 35 51", "#243965", 1.8);
    const meteor = path("M46 23L19 43L17 41", "#cfb9f7") + star(18, 42, 5)
        + path("M50 31L34 44L33 43", "#9b9ae6") + star(33, 44, 2);
    const skyDetail = sky === "dawn" ? sunrise : moon + (sky === "sky" ? meteor : mirror(meteor));
    const clouds = fade(0.48, path("M-85 44Q-62 43 -61 53Q-49 47 -42 57L-33 59H-85 M-85 65H-57Q-53 65 -48 67H-85 M82 50Q59 45 54 55Q43 54 36 59Q22 57 17 62H82 M16 66H68Q67 69 50 69H10", "#b694eb")
        + path("M-82 77Q-44 66 -31 76Q-26 73 -17 79Q3 79 6 81H-82M88 89Q64 77 56 85Q43 82 34 88Q18 88 13 92H88", "#f6b8d4"));
    const city = repeat(3, layer => repeat(12, i => {
        const roof = ["#685597", "#413f80", "#2c2c59"][layer];
        const base = 91 + 15 * layer + 14 * Math.sin(8 * i + layer * 15 + x);
        const gable = i % 3 ? "" : path("M-4 1L9 -10L21 1Z", roof);
        const antenna = i % 4 ? "" : line("M9 0V-20M6 -15H12M7 -18H11", roof, 0.8);
        const windows = repeat(9, j => {
            const lit = (i * 7 + j * 11 + layer) % 9;
            return lit > 4 ? "" : box(3 + (j % 3) * 4.5, 3 + Math.floor(j / 3) * 7, 2, 3,
                lit === 0 ? gold : "#a289c1");
        });
        return place(-89 + 16 * i - layer * 5, base, box(0, 0, 17, 85, roof)
            + box(3, -4, 3.5, 5, roof) + gable + antenna + windows);
    }));
    const glass = cut("glass", path(arch, ink), box(-82, 0, 166, 155, sky) + stars + skyDetail + clouds + city
        + fade(0.07, path("M-100 100L-6 -12H14L-80 100M-74 100L20 -12H24L-70 100M10 156L90 60V69L18 156", "#ffffff")));
    const bars = "M0 4V150M-80 89H80";
    const frame = line(bars, ink, 6) + line(bars, "#704e79", 3)
        + line("M-80 87H80M-2 4V84", "#ae8bb7", 1)
        + box(-95, 146, 190, 10, ink, 3) + box(-94, 145, 188, 5, "#815474", 2)
        + box(-91, 145, 182, 2, "#d09098", 1);
    return place(x, y, oval(0, 86, 138, 125, "glowBlue") + panes + glass + frame, 0, scale);
}

function curtains(x, y) {
    const cloth = path("M-96 -20L-43 -15Q-41 44 -75 90Q-60 118 -58 167Q-70 173 -77 165Q-84 171 -95 165Z", "cloth", ink, 2.5)
        + path("M-61 -9Q-56 33 -78 81Q-64 40 -72 -8M-90 -8Q-77 23 -84 74L-95 -2M-76 99Q-75 127 -70 164L-77 162M-85 96Q-85 124 -82 163L-89 165", "#422957")
        + line("M-44 -9Q-45 45 -78 91Q-64 119 -61 166", "#f49994", 2)
        + line("M-52 -10Q-50 25 -60 46M-82 5L-81 34", "#ab6284", 1.5)
        + line("M-95 86Q-86 92 -74 89M-94 91Q-82 96 -74 92M-77 92Q-70 94 -68 106", gold, 2.4)
        + star(-68, 108, 7, gold) + star(-68, 108, 3);
    return place(x, y, cloth + mirror(cloth));
}

function bedsideLamp(x, y, scale) {
    const stem = path("M-28 -2Q-12 -29 -17 -45H17Q12 -29 28 -2Q24 9 -12 6Q-24 6 -28 -2", "stem", ink, 2.6)
        + path("M-12 -44Q-10 -20 -17 -12Q-1 -9 -2 -42", "#ffcc88")
        + oval(8, -20, 3, 5, "#e79169") + star(2, -11, 4)
        + oval(0, 5, 34, 6, ink) + oval(0, 2, 32, 5, "#a0535e")
        + line("M-28 1Q-16 5 14 4", gold, 2);
    const cap = path("M-52 -47C-48 -69 -28 -89 -4 -89C28 -89 43 -74 53 -47C59 -30 -59 -30 -52 -47Z", "cap", "#561f47", 3)
        + path("M-42 -58Q-25 -87 8 -84Q-20 -80 -34 -61Z", "#ff975e")
        + path("M30 -76Q48 -61 51 -48L41 -50Z", "#c33f54")
        + oval(0, -44, 53, 13, "#ffac63") + oval(0, -45, 50, 10, "#ffe9a0")
        + repeat(13, i => line(`M${i * 4 - 24} -53L${i * 8 - 48} -${36 + Math.abs(6 - i) ** 2 / 5}`, "#ffbf70", 1.4))
        + oval(0, -44, 21, 7, "#fff6bb")
        + line("M-52 -45C-50 -61 49 -61 52 -45", "#ffefa5", 3)
        + [[-35,-64,5,3,-34],[-10,-69,8,6,-7],[16,-61,6,3,10],[23,-76,5,3,23],[37,-62,3,3,0],[-13,-84,5,2,-10]]
            .map(([cx,cy,a,b,angle]) => place(cx, cy, oval(0,0,a,b,"#ffe496"), angle)).join("")
        + star(6, -79, 4) + star(-24, -60, 3);
    const chimes = line("M-40 -40V-22M36 -40V-28M43 -39V-15", gold)
        + star(-40, -20, 6, gold) + star(43, -14, 5) + light(36, -27, 2);
    return place(x, y, dot(0, -50, 105, "glowAmber") + stem + chimes + cap
        + fade(0.32, oval(0, -43, 78, 47, "glowAmber")), 0, scale);
}

function chest(x, y, width) {
    const drawer = box(0, 0, width - 18, 27, ink, 3)
        + box(2, 2, width - 22, 21, "#5c3754", 2)
        + box(4, 5, width - 26, 16, "#422f50", 2)
        + oval(width / 2 - 9, 15, 6, 4, ink) + oval(width / 2 - 9, 12, 4, 3, "#c0766a");
    return place(x, y, box(0, 0, width, 125, "#302344", 4)
        + repeat(4, i => place(9, 13 + 29 * i, drawer))
        + box(-6, 0, width + 12, 11, ink, 3) + box(-6, -1, width + 12, 7, "#854358", 3)
        + box(-4, 0, width + 8, 2.5, "#d68272", 2));
}

function print(x, y, angle, scale = 1, subject = "hills") {
    const frame = box(-28, -32, 59, 74, ink, 2) + box(-29, -36, 58, 73, "#ab6260", 3)
        + box(-27, -34, 54, 69, "#66374c", 2) + box(-24, -31, 48, 63, "#d99574")
        + box(-20, -27, 40, 55, "#70456b");
    const hills = dot(4, -8, 12, "#ffb569")
        + path("M-20 6Q-13 -8 2 6L20 -4V28H-20", "#493c6a")
        + path("M-20 11Q-5 21 20 4V28H-20", "#303454")
        + star(-11, -18, 4) + star(14, -21, 2)
        + line("M-8 19H5M3 22H10M-10 24H0", "#e1907b", 1.6);
    const flower = box(-20, -27, 40, 55, "#235265")
        + line("M0 27V-10", "#7dae85", 3)
        + path("M0 23Q-12 22 -15 8Q-3 9 0 23M0 18Q0 7 15 4Q11 18 0 18", "#7dae85")
        + repeat(6, i => place(0, -9, oval(0, -8, 5, 8, "#e76e66"), i * 60))
        + dot(0, -9, 6, lemon);
    return place(x, y, frame + (subject === "flower" ? flower : hills), angle, scale);
}

function bed(x, y) {
    const board = "M0 75V-36Q6 -56 36 -60Q70 -85 119 -60Q170 -104 247 -42V75Z";
    const tuft = repeat(10, i => place(20 + 22 * i, -35 + (i % 2) * 16,
        path("M-16 -10L0 -2L16 -10L3 0L16 12L0 3L-16 12L-3 0Z", "#4d3056") + dot(0, 0, 2, "#cd7a82")));
    const cushion = path("M0 -23Q-8 -37 9 -32Q38 -38 65 -27Q85 -30 74 -16Q78 -2 67 7Q74 20 55 14H7Q-14 20 -7 8Q-14 -4 0 -23", "pillow", ink, 2.5)
        + path("M-3 -27Q12 -25 17 -18L3 -23M73 -23L53 -14L67 -17M-5 6L12 2H0", "#97668a")
        + line("M10 -30Q35 -34 62 -25", "#ffc4b1", 2);
    const duvet = "M-37 10Q-24 -10 13 -4Q55 -13 91 -6Q136 -15 173 -8Q243 -9 254 10V113H-45Z";
    return place(x, y, path(board, "#663d61", ink, 13) + path(board, "none", "#995572", 8)
        + path(board, "none", "#e58d7d", 1.5) + tuft
        + box(-7, -51, 13, 136, "#543152", 3) + dot(-1, -53, 11, ink) + dot(-1, -54, 8, "#b35f72")
        + dot(-3, -57, 3, gold) + place(96, 3, cushion, -15) + place(7, -6, cushion, 9, 1.1)
        + path(duvet, "duvet", ink, 3)
        + repeat(6, i => place(i * 48 - 9, 31, star(0, 0, 10, "#875fa5")
            + star(16, -7, 4, "#695397") + star(24, 18, 6, "#6f56a1")))
        + path("M-42 20Q-44 1 -31 -6Q-17 -15 8 -12Q41 -20 68 -12Q147 -23 201 -15Q259 -18 257 9Q245 4 226 6Q142 0 82 9Q40 1 -5 13Q-28 8 -42 20", "cloth", ink, 2)
        + line("M-38 11Q-19 1 -4 6Q44 -5 80 3Q165 -10 232 0", "#e2888c", 2));
}

function houseplant(x, y, size = 1) {
    const stem = line("M0 9Q-13 -17 -2 -46", "#324357", 3);
    const leaf = path("M-2 -44Q-24 -45 -29 -74Q-26 -87 -31 -100Q-10 -99 3 -83L11 -62L3 -66Q10 -60 9 -52Q7 -44 -2 -44", "leaf", ink, 2)
        + path("M-3 -46Q1 -70 -28 -96Q-6 -73 -3 -46", "#9fc692")
        + path("M-8 -65L-23 -71L-9 -62M-11 -72L-23 -81L-13 -70M1 -77L-6 -63L4 -73", "#263850");
    const branches = [-44, 26, 0, 77, 45, -23].map((a, i) =>
        place(0, -12, stem + leaf, a, [0.87, 1.17, 1.12, 0.76, 0.88, 0.68][i])).join("");
    const pot = path("M-26 -29H26L20 0Q0 5 -20 0Z", "#8d4c59", ink, 2.5)
        + path("M-19 -18L-16 -3H-6L-8 -18", "#b86662") + box(-29, -31, 58, 11, ink, 3)
        + box(-28, -31, 56, 8, "#d47c63", 3) + box(-24, -30, 19, 2, gold, 1);
    return place(x, y, branches + pot, 0, size);
}

function mobile(x, y, scale) {
    const ring = (radius, color, weight) => `<circle r="${radius}" fill="none" stroke="${color}" stroke-width="${weight}"/>`;
    const cords = line("M0 -94V-39M-24 25V49M24 25V49M0 33V59", gold)
        + star(-24, 51, 6, gold) + star(24, 51, 6, gold) + star(0, 63, 8, gold);
    const dial = ring(34, ink, 6) + ring(34, "#ef996e", 2.5) + ring(29, "#ce7164", 0.8)
        + repeat(12, i => place(0, 0, star(0, -30, 5, gold), i * 30))
        + star(0, 0, 25, "#d17a67") + place(0, 0, star(0, 0, 25, "#d17a67"), 90)
        + dot(0, 0, 11, "#6c3559") + ring(11, gold, 1.5) + star(0, 0, 8);
    return place(x, y, cords + dial, 0, scale);
}

// Tiny personal objects live in the backdrop, outside the collision map.
function polish(x, y, tint, scale = 1) {
    const cap = box(-4.6, -34, 9.2, 19, ink, 1.7)
        + box(-3, -33, 2.2, 14, "#755371", 1) + box(-4, -19, 8, 2, gold);
    const bottle = box(-9, -18, 18, 18, ink, 5) + box(-7, -16, 14, 14, tint, 3)
        + line("M-4 -12V-7", "#fff3cb", 1.7) + star(2, -9, 4) + dot(4, -5, .8, lemon);
    return place(x, y, cap + bottle, 0, scale);
}

function die(x, y, scale = 1) {
    const outline = "M0 -32L15 -24L16 -9L0 0L-16 -9L-15 -24Z";
    return place(x, y, path(outline, "#4b356f", ink, 3.5)
        + path("M0 -32L-8 -22L-15 -24Z M-8 -22H8L0 -6Z", "#986bb8")
        + path("M-15 -24L-16 -9L-8 -22M16 -9L8 -22H-8L15 -24L0 -32L8 -22Z", "#724e9b")
        + line(outline + " M-15 -24L-8 -22L0 -32L8 -22L15 -24M-16 -9L-8 -22H8L16 -9L0 -6L-16 -9M-8 -22L0 -6L8 -22M0 -6V0", "#efb06c", 1.05)
        + line("M-4 -19Q-1 -21 -1 -18L-4 -15H-1 M2.5 -20Q.8 -20 .8 -17.5Q.8 -15 2.5 -15Q4.2 -15 4.2 -17.5Q4.2 -20 2.5 -20Z", lemon, 1.1),
        -7, scale);
}

function wizard(x, y) {
    const base = box(-18, -6, 36, 7, ink, 3) + oval(0, -6, 18, 5, "#7b465b")
        + oval(0, -6, 14, 3, "#5a917b") + dot(-12, -6, 2, "#b2d167");
    const cloak = path("M-7 -25Q-9 -13 -15 -7Q-7 -2 9 -6Q15 -9 10 -16L7 -24Z", "#368370", ink, 1.7)
        + path("M-5 -19Q-5 -11 -9 -8L-1 -8L0 -17", "#73baa0")
        + star(6, -12, 3, gold) + line("M-13 -8Q-6 -5 9 -8", gold, 1.2);
    const head = oval(-1, -25, 10, 8, ink) + oval(0, -26, 5, 4.8, "#e49d72")
        + path("M-7 -24Q-6 -17 -3 -12Q7 -16 7 -25Q3 -22 -2 -24Z", "#ffdaaa", ink, 1)
        + dot(-2, -26, 1, ink) + dot(3, -26, 1, ink)
        + path("M-15 -28Q-15 -30 -10 -31Q-9 -45 10 -48Q5 -43 10 -33L17 -31Q14 -26 -15 -28Z", "#41568a", ink, 2)
        + line("M-9 -32Q1 -31 10 -34", gold, 2.2) + star(-1, -39, 3);
    const wand = line("M16 -6L19 -31", ink, 3) + line("M16 -6L19 -31", "#ad714e", 1.2)
        + dot(19, -33, 4.3, ink) + dot(19, -33, 3, "#7ad6b5") + dot(18, -34, 1, lemon)
        + dot(16.5, -19, 3, "#eb9771");
    return place(x, y, base + cloak + head + wand, 0, 0.93);
}

function gamePad(x, y) {
    const shell = "M-23 -1Q-29 3 -27 -10L-23 -24Q-20 -32 -9 -30L-4 -28H5L9 -30Q20 -32 23 -22L27 -8Q31 7 21 -1L13 -9H-13Z";
    return place(x, y, path(shell, "#9c6294", ink, 2) + path("M-24 -16Q-22 -29 -12 -28L-2 -26L12 -28Q20 -29 23 -17L14 -11H-14Z", "#df9aa2")
        + line("M-20 -19H-10M-15 -24V-14", ink, 3)
        + dot(11, -18, 2.7, "#2e717b") + dot(18, -21, 2.7, "#c13f5e")
        + dot(-5, -13, 3, ink) + dot(5, -13, 3, ink)
        + box(-3,-22,6,2.6,lemon,1.3), 5, .94);
}

function noodles(x, y, size = 1) {
    const sticks = line("M5 -18L24 -53M9 -17L32 -49", ink, 3.3)
        + line("M5 -18L24 -53M9 -17L32 -49", "#d79262", 1.85);
    const bowl = oval(0, -23, 26, 6, ink) + oval(0, -23, 24, 4, "#db6942")
        + place(-7,-24,box(-8,-9,15,12,"#20454f",2),-13)
        + oval(2,-24,9,6,"#ffe5bb") + dot(3,-24,4,"#ffa552")
        + repeat(5,i=>dot(-14+i*8,-22 + Math.sin(i*4)*1.5,1.7,"#84bc70"))
        + path("M-26 -23Q0 -16 26 -23Q22 -7 10 -3V0H-10V-3Q-22 -8 -26 -23Z","#3f8597",ink,2.2)
        + line("M-23 -18Q0 -12 23 -18M-19 -12Q0 -7 19 -12",lemon,1.5)
        + line("M-11 -37Q-15 -42 -11 -46M-2 -34Q-6 -40 -1 -48","#ffe7bd",1.5);
    return place(x,y,sticks+bowl,0,size);
}

function bedroom() {
    return wall() + print(149, 69, -6, 0.67) + mobile(438, 61, 0.68) + print(538, 51, 11, 0.83)
        + print(602, 54, -7, 0.61, "flower") + mobile(777, 73, 1.06)
        + nightWindow(283, 8, 1, "sky") + curtains(283, 0)
        + chest(11, 162, 136) + bedsideLamp(80, 155, 1.03)
        + polish(121, 161, "#d36d95", 0.71) + polish(136, 161, "#74c687", 0.91)
        + bed(421, 164) + chest(668, 175, 101) + bedsideLamp(710, 169, 0.77)
        + chest(784, 163, 165) + houseplant(874, 159, 1.07)
        + wizard(806, 161) + die(835, 161, .72) + die(929, 161, .97)
        + fairyLights(16, [[178, -6, 25], [377, -13, 24], [637, 3, 26], [830, -9, 40], [975, 2, 25]])
        + vine(17, -1, 13) + vine(34, -7, 8) + vine(183, -3, 8, 1.05) + vine(197, -2, 6, 0.8)
        + vine(384, -9, 11) + vine(489, -5, 6) + vine(646, -5, 9) + vine(826, -8, 6) + vine(945, -6, 13);
}

function standingLamp(x, y) {
    const rim = "M-45 7Q-4 18 45 7";
    const shade = path("M-26 -43Q0 -50 26 -43L45 7Q0 18 -45 7Z", "shade", "#572542", 3)
        + path("M-24 -42L-40 5L-31 7L-18 -43M26 -41L39 6L29 7L18 -42M-9 -44L-13 8H-2L-1 -44", "#fb9154")
        + line("M-26 -40Q0 -46 26 -40", "#ae4f52", 3)
        + repeat(13, i => {
            const top = 12 - ((i - 6) / 3) ** 2;
            return line(`M${i * 7 - 42} ${top}v5`, "#ffa967", 2) + dot(i * 7 - 42, top + 6, 1.9, gold);
        })
        + line(rim, "#bc5951", 5) + line(rim, "#ffe691", 2);
    return place(x, y, oval(0, 25, 105, 119, "glowAmber")
        + box(-5, -53, 10, 209, ink, 4) + box(-3, 12, 2, 180, "#c38169")
        + dot(0, 36, 10, "#603551") + dot(-3, 33, 4, "#ec9863")
        + line("M31 8V42", "#be7a62", 2) + star(31, 45, 8, gold) + shade);
}

// Brush Buddy, drawn from the supplied reference. The plush tail folds
// across the bottom of the upright body before curling up on the left.
function sofa(x, y) {
    const cushion = path("M-25 -29Q-30 -36 -19 -31Q0 -38 23 -28Q37 -31 30 -21Q37 2 27 20Q34 34 21 28Q-8 31 -23 24Q-35 29 -30 17Q-37 -9 -25 -29", "cushion", ink, 2.5)
        + path("M-15 0L0 -19L15 0L0 19Z", "#9d3e56") + star(0, 0, 15)
        + line("M-18 -26Q2 -30 22 -23M26 -19Q30 0 23 16", "#ffb983", 1.5);
    const back = box(-113, -68, 226, 102, "sofa", 24)
        + repeat(3, i => place(i * 70 - 105, -63, box(0, 0, 68, 81, "#164052", 16)
            + box(2, 1, 64, 78, "sofa", 14) + line("M7 20Q6 4 21 4H50Q60 4 61 16", "#64a8a0", 1.5)
            + path("M18 14L34 26L50 14L39 30L50 47L34 35L18 47L29 30", "#265467")
            + dot(34, 30, 4, "#1b374e") + dot(34, 31, 3, "#3b7579")));
    const roll = box(-23, -36, 46, 84, "#203c54", 20)
        + dot(0, -15, 23, ink) + dot(0, -15, 20, "sofa") + dot(0, -15, 15, "#215269")
        + dot(0, -15, 13.5, "sofa") + dot(0, -15, 5, "#23586b") + dot(-2, -17, 2, "#70a69a");
    const quilt = path("M57 6Q75 0 104 11L102 70Q82 75 52 69Z", "cloth", ink, 2)
        + line("M61 9L59 60M98 13L95 60M55 57Q85 65 102 60", "#db8382", 3)
        + repeat(7, i => line(`M${55 + i * 7} 68l-1 8`, "#de8f89", 3)) + star(79, 35, 13, "#eea373");
    return place(x, y, box(-134, -18, 268, 107, "#232644", 16) + back
        + place(-79, -22, cushion, -20) + place(72, -20, cushion, 17, 1.08)
        + box(-126, 3, 253, 73, "#18354f", 12)
        + repeat(2, i => place(-112 + 112 * i, 1, box(0, 0, 110, 29, "sofa", 12)
            + line("M7 8Q10 5 34 5H96", "#65a596", 2)))
        + place(-113, 0, roll) + place(113, 0, roll) + quilt);
}

function volumes(x, y, count) {
    const jackets = ["#623455", "#27626d", "#a45664", "#cc785f", "#464472"];
    return place(x, y, repeat(count, i => {
        const h = 27 + Math.round(5 * Math.sin(i * 2 + count));
        const spine = box(0, -h, 8, h, jackets[(i * 3 + count) % 5], 1.2)
            + box(1, 4 - h, 6, 1, gold) + box(1, -5, 6, 1, "#f69872")
            + star(4, -13, 3, "#d89479");
        return place(i * 9, 0, spine, i === count - 1 ? 13 : 0);
    }));
}

function bookcase(x, y) {
    const shelves = repeat(4, i => place(9, 45 + 44 * i, box(-6, 0, 121, 6, "#62354e")
        + box(-6, 0, 121, 1, "#c07b6c")));
    return place(x, y, box(0, 0, 127, 205, "#5a324a", 4) + box(8, 0, 111, 202, "#211b39", 4)
        + box(-5, -2, 137, 9, "#853f4e", 4) + box(-4, -2, 134, 2, "#f29a64", 1)
        + shelves + volumes(12, 45, 10) + volumes(12, 89, 5) + volumes(40, 133, 7)
        + volumes(14, 177, 10) + bedsideLamp(93, 86, 0.42)
        + houseplant(26, 131, 0.32) + houseplant(70, -4, 0.48)
        + vine(10, 2, 9, 0.7) + vine(123, 1, 13, 0.88) + vine(116, 0, 6, 0.84));
}

function television(x, y) {
    const screen = box(10, 9, 81, 65, ink, 15) + box(13, 12, 75, 58, "screen", 13)
        + repeat(13, i => fade(0.18, box(18, 16 + 4 * i, 65, 1.5, "#432752")))
        + path("M21 24Q24 17 29 17H42L20 44", "#b7d7bc")
        + line("M37 37Q39 41 43 37M57 37Q59 41 63 37M44 46Q50 51 56 46", "#36516a", 2.5)
        + star(70, 27, 5) + star(28, 48, 3);
    const knobs = repeat(2, i => place(104, 19 + i * 19, dot(0, 0, 8, ink)
        + dot(0, 0, 6, "#a77376") + line("M-2 3L2 -3", gold, 2), i * 60));
    return place(x, y, line("M27 -33L50 3L79 -40", ink, 3) + dot(27, -33, 3, ink)
        + dot(79, -40, 3, ink) + oval(51, 1, 17, 9, ink)
        + box(0, 0, 121, 86, ink, 13) + box(3, 1, 115, 80, "#814053", 11)
        + box(7, 2, 107, 3, "#d47564", 2) + screen + knobs
        + repeat(5, i => box(98, 50 + 5 * i, 12, 2, ink, 1))
        + oval(50, 40, 78, 72, "glowTV"));
}

function lounge() {
    return wall("loungeWall") + print(184, 58, -9, 0.7, "flower") + print(365, 52, 8, 0.9)
        + mobile(272, 51, 0.8) + nightWindow(703, 15, 0.93, "dusk")
        + standingLamp(83, 91) + bookcase(463, 55) + chest(800, 180, 136)
        + television(808, 95) + chest(368, 173, 92) + houseplant(414, 169, 1.03) + sofa(258, 165)
        + noodles(661, 151, .86) + gamePad(744, 150)
        + vine(56, -2, 5, 0.83) + vine(138, -3, 10, 0.89)
        + vine(452, -7, 8) + vine(601, -3, 10) + vine(620, -6, 6) + vine(939, -9, 11)
        + fairyLights(-15, [[138, 2, 26], [298, -11, 15], [455, -13, 32], [604, 4, 18],
            [795, -8, 24], [990, 6, 31]]);
}

function duck(x, y, scale = 1, angle = 0) {
    const body = path("M-15 -15A10 10 0 1 1 1 -16Q9 -13 19 -20Q20 1 2 1H-8Q-23 -1 -15 -15", "#ffca3e", ink, 2)
        + path("M-3 -12Q3 -8 13 -14Q10 -2 0 -4Q-7 -6 -3 -12", "#ee952f")
        + line("M-12 -27Q-8 -31 -3 -28M-2 -12Q2 -10 7 -11", "#fff3ad", 2.3);
    const face = path("M-15 -22Q-18 -19 -24 -20Q-22 -12 -12 -16Z", "#ff7049", ink, 1.5)
        + dot(-10, -23, 2.3, ink) + dot(-10.5, -23.6, 0.7, "#fffac6")
        + oval(-5, -19, 2.5, 1.6, "#f58651");
    return place(x, y, body + face, angle, scale);
}

function fridge(x, y) {
    const grip = box(0, 0, 15, 42, "#174053", 7) + box(1, -1, 9, 38, "#baa082", 4)
        + box(2, 2, 4, 28, "#fedd9d", 2);
    const magnet = (mx, my, color) => place(mx, my,
        dot(2, 3, 5.5, "#275268") + dot(0, 0, 5, color) + dot(-1, -2, 1.7, "#ffdda2"));
    const postcard = place(57, 49, print(0, 0, 0, 0.65) + magnet(-4, -24, "#eb7861"), -13);
    const note = place(88, 125, box(-20, -22, 45, 53, "#2c4e60", 2)
        + box(-22, -24, 43, 52, "#ebc687", 2) + magnet(4, -22, "#9d62ab")
        + path("M1 11Q-20 -2 -10 -7Q-5 -10 0 -4Q7 -11 12 -5Q18 0 1 11", "#d4595e")
        + line("M-8 17L9 16", "#b37968", 2), 12);
    return place(x, y, box(0, 0, 153, 267, ink, 22)
        + box(4, 2, 144, 85, "fridge", 20) + box(4, 63, 144, 24, "#246174", 6)
        + line("M10 27Q10 8 30 8H118Q138 8 138 25", "#a6cfa8", 3)
        + box(4, 92, 144, 165, "fridge", 8) + box(10, 94, 130, 3, "#aad6be", 2)
        + place(123, 36, grip) + place(123, 103, grip)
        + postcard + note + magnet(24, 60, "#e8a857") + duck(98, 64, 0.95, 10)
        + magnet(34, 124, "#ed8068"));
}

function pendant(x, y, scale) {
    const lamp = line("M0 -132V-20", ink, 3) + box(-9, -25, 18, 13, "#9c4c45", 3)
        + oval(0, 17, 82, 95, "glowAmber") + dot(0, 8, 14, lemon)
        + path("M-32 9Q-23 -16 0 -18Q22 -17 32 9Z", "copper", ink, 2)
        + path("M-26 6Q-20 -6 -6 -11L-15 6", "#f2aa6e")
        + box(-35, 6, 70, 6, "#622a43", 2) + box(-33, 9, 66, 3, "#ffe298", 1);
    return place(x, y, lamp, 0, scale);
}

function faucet(x, y) {
    const spout = "M0 -4V-37C0 -70 38 -70 38 -40";
    return place(x, y, line(spout, ink, 13) + line(spout, "#448091", 9)
        + line("M-2 -7V-39Q-1 -60 18 -61", "#95cbbe", 2)
        + box(31, -45, 14, 10, "#315067", 2) + box(32, -43, 11, 3, "#88b9ac", 1)
        + box(-10, -9, 20, 12, "#345370", 3)
        + box(9, -4, 68, 6, ink, 2)
        + line("M-17 0V-21M-22 -17H-11", ink, 6)
        + line("M-17 0V-21M-22 -17H-11", "#68a496", 3)
        + path("M38 -29Q32 -20 38 -20Q44 -20 38 -29", "#b6e4de"));
}

function jar(x, y, color, size = 1) {
    const glass = box(-15, -35, 30, 36, "#18314b", 6) + box(-13, -33, 26, 32, "#427987", 5)
        + box(-11, -23, 22, 20, color, 3) + box(-12, -41, 24, 7, ink, 2)
        + box(-10, -41, 20, 5, "#bd7155", 1) + box(-10, -40, 16, 2, "#f9b47b")
        + line("M-9 -19V-27Q-9 -29 -6 -29", "#abdad0", 2)
        + star(2, -15, 5, "#f8cba2");
    return place(x, y, glass, 0, size);
}

function kettle(x, y) {
    const handle = "M-29 -38C-50 -99 48 -105 32 -38";
    const steam = "M-52 -51C-57 -64 -28 -68 -43 -82S-72 -74 -72 -96C-72 -114 -48 -119 -47 -105Q-47 -96 -56 -98";
    const body = path("M-36 -3Q-54 -15 -45 -35C-31 -69 32 -62 42 -32Q49 -12 33 -2Z", "cap", ink, 2.5)
        + path("M-36 -28Q-33 -44 -20 -43Q-10 -41 -18 -32Q-22 -27 -23 -20Q-33 -15 -36 -28", "#ff9569")
        + path("M29 -42Q50 -23 33 -8H14Q38 -17 29 -42", "#ad394e")
        + path("M-36 -33Q-58 -30 -58 -43L-48 -47Q-49 -37 -32 -42", "#fc8958", ink, 2)
        + line("M-60 -42L-47 -48", "#ffbd69", 4)
        + star(3, -26, 12, "#ffdd8c") + star(17, -31, 4) + star(-10, -18, 3)
        + box(-38, -8, 76, 9, "#653045", 4) + box(-35, -7, 70, 3, "#c26b5f", 1)
        + oval(0, -52, 24, 6, ink) + oval(0, -54, 21, 4, gold) + oval(0, -60, 8, 6, ink);
    return place(x, y, oval(0, -42, 113, 100, "glowAmber")
        + fade(0.4, line(steam, "#ffddba", 5)) + line(steam, "#ffefa4", 1.5)
        + star(-30, -73, 6) + star(-83, -88, 4) + star(-39, -119, 4)
        + line(handle, ink, 10) + line(handle, "#ab695e", 5)
        + line("M-23 -76Q-3 -95 22 -80", ink, 10)
        + oval(0, -1, 53, 8, ink) + oval(0, -3, 47, 6, "#ffb24e") + body);
}

function pans(x, y) {
    const pan = (dx, dy, r, shade) => line(`M${dx} 0v${dy}`, ink, 6)
        + dot(dx, dy, r, ink) + dot(dx, dy, r - 2, shade)
        + dot(dx, dy, r - 5, "#4d3248") + dot(dx, dy, r - 6, shade)
        + dot(dx, 1, 1.5, "#ce8a67");
    return place(x, y, box(-23, -3, 173, 7, ink, 3) + box(-23, -3, 173, 3, "#a26b62", 2)
        + pan(0, 39, 21, "#29556a") + pan(39, 61, 25, "copper")
        + pan(84, 41, 20, "#24475f") + pan(122, 68, 24, "copper"));
}

function tileWall() {
    const tiles = repeat(30, i => repeat(6, j => {
        const motif = (i + j) % 2 ? "" : path("M16 7L24 16L16 25L8 16Z", "#245064") + star(16, 16, 5, "#488581");
        return place(32 * i, 32 * j, box(1, 1, 31, 31, "#2b636c", 3)
            + box(4, 2, 25, 1, "#407a78", 0.5) + motif);
    }));
    return box(0, 0, 960, 270, "#1b3c50") + tiles + box(0, 0, 960, 144, "tileShade");
}

function kitchen() {
    const counter = box(143, 158, 840, 112, "#22304b")
        + repeat(9, i => place(150 + 94 * i, 177, box(0, 0, 90, 95, "#28455a", 3)
            + box(5, 7, 80, 85, "#23364f", 3) + box(26, 11, 40, 6, "#a16a61", 3)))
        + box(151, 159, 815, 14, ink, 2) + box(151, 159, 815, 8, "#964f51")
        + box(151, 158, 815, 3, "#e4946b");
    const cooker = box(535, 163, 174, 120, ink, 4)
        + box(538, 167, 168, 28, "#37546a", 4) + box(548, 202, 148, 50, "#49324c", 6)
        + box(556, 209, 132, 49, "#714150", 5) + box(577, 198, 91, 6, "#798690", 4)
        + repeat(5, i => place(558 + 32 * i, 181, dot(0, 0, 10, ink)
            + dot(-1, -1, 8, "#698090") + line("M-1 -7V-3", lemon, 2), i * 18 - 40));
    return tileWall()
        + nightWindow(288, 11, 0.94, "dawn") + counter + cooker
        + fridge(24, 26) + faucet(268, 158)
        + jar(207, 157, "#b65959", 0.89) + duck(236, 146, 0.5)
        + houseplant(374, 156, 0.68)
        + jar(458, 156, "#c8794f", 1.13) + jar(495, 156, "#793c61", 0.9)
        + pans(751, 35) + kettle(625, 154)
        + jar(764, 155, "#843e57", 0.96) + jar(793, 156, "#db7756", 0.71)
        + noodles(849, 156, .86) + houseplant(905, 156, 0.71)
        + pendant(441, 53, 0.86) + pendant(695, 37, 0.92)
        + vine(20, -3, 6) + vine(190, -5, 10) + vine(386, -3, 8, 0.93)
        + vine(523, -7, 6) + vine(926, -6, 10)
        + fairyLights(5, [[185, -10, 22], [393, -6, 21], [548, -9, 33], [716, 3, 21], [979, -12, 25]]);
}

function wall(color = "wall") {
    const pattern = repeat(30, i => repeat(6, j => {
        const motif = path("M0 -6Q3 0 0 4Q-3 0 0 -6M-6 -1Q-2 -1 -1 4Q-5 3 -6 -1M6 -1Q2 -1 1 4Q5 3 6 -1", gold);
        return place(32 * i + j % 2 * 16, 10 + 26 * j, motif);
    }));
    return box(0, 0, 960, 270, color) + fade(0.095, pattern)
        + box(0, 162, 960, 108, "#352449")
        + repeat(32, i => box(30 * i, 162, 2, 108, ink) + box(30 * i + 2, 164, 1, 100, "#754769"))
        + box(0, 159, 960, 11, ink) + box(0, 160, 960, 6, "#704161");
}

// Panels meet at one solid post. Small wisps of light stay on the inner
// edge so that even a half-visible post reads as part of the architecture.
function passage(color, art, garland) {
    const post = box(0, 0, 23, 270, ink) + box(2, 0, 18, 270, "#65394c")
        + box(5, 0, 4, 270, "#965364") + box(11, 0, 6, 270, "#482940")
        + box(0, 20, 26, 12, ink, 2) + box(0, 22, 25, 6, "#a56459", 2)
        + box(0, 181, 26, 11, ink, 2) + box(0, 183, 25, 6, "#844752", 2)
        + star(11, 79, 11, gold) + star(11, 101, 5, gold) + vine(23, -6, 9, 0.84);
    return (color === "tiles" ? tileWall() : wall(color)) + art
        + fairyLights(-7, garland) + post;
}

function clock(x, y, scale) {
    return place(x, y, dot(0, 3, 36, ink) + dot(0, 0, 34, "#bb6a54") + dot(0, 0, 30, ink)
        + dot(0, 0, 27, "#efd99e") + repeat(12, i => place(0, 0, box(-1, -25, 2, 4, "#6d4051"), i * 30))
        + line("M-13 -10L0 0L11 -16", "#4a2942", 3) + dot(0, 0, 3, "#c15c52"), 0, scale);
}

function ledge(x, y, width) {
    return place(x, y, box(0, 0, width, 9, ink, 2) + box(1, 0, width - 2, 5, "#9d5956", 2)
        + box(2, -1, width - 4, 2, "#d69771", 1)
        + path(`M12 8h17l-17 14ZM${width - 12} 8h-17l17 14Z`, ink));
}

function cupboard(x, y, dresses) {
    const inside = box(0, 0, 223, 243, ink, 11) + box(5, 3, 213, 239, "#734156", 6)
        + box(13, 5, 197, 229, "#2d203b", 4) + ledge(-6, -3, 235);
    const robe = shade => path("M-8 0L-27 9L-32 33L-21 37L-17 24L-20 77Q0 85 22 78L17 22L21 37L32 32L27 8L8 0Z", shade, ink, 2)
        + path("M-11 0L0 18L11 0L0 35Z", gold)
        + line("M0 31V78M-16 50L-14 72M15 49L14 72", "#482341", 2)
        + line("M-18 70Q0 77 21 72", gold, 1.5);
    const contents = dresses
        ? box(13, 22, 197, 5, "#ba8267") + repeat(5, i => place(46 + i * 33, 47,
            line("M-13 3L0 -10Q-10 -27 0 -26Q6 -26 5 -21M0 -10L14 3", "#c58b75", 1.6)
            + robe(["#824466", "#315b72", "#9e5d69", "#423368", "cloth"][i]),
            i % 2 ? 4 : -3, 1)) + ledge(9, 141, 205)
            + volumes(22, 180, 7) + volumes(128, 180, 7) + ledge(9, 181, 205)
        : repeat(3, i => place(12, 57 + 55 * i, repeat(7, j =>
            jar(15 + j * 28, 0, ["#c37a49", "#46816e", "#965b71", "#984757"][(j + i) % 4],
                0.66 + ((j * 3 + i) % 5) / 16)) + ledge(-3, 1, 207)));
    return place(x, y, inside + contents + vine(211, 2, 9, 0.9));
}

function chair(x, y, scale) {
    const back = "M-38 0V-60Q-38 -94 0 -93Q38 -94 38 -60V0";
    return place(x, y, line(back, ink, 12) + line(back, "#835366", 7)
        + repeat(5, i => box(-27 + i * 12, -72, 6, 80, "#5b3957", 2))
        + line("M-38 -72Q0 -90 38 -72", "#b5776c", 9)
        + box(-42, 7, 10, 72, ink) + box(32, 7, 10, 72, ink)
        + box(-51, -2, 102, 18, ink, 7) + box(-49, -3, 98, 14, "cloth", 6), 0, scale);
}

function wardrobe() {
    return passage("wall", houseplant(69, 237, 1.31) + cupboard(124, 30, true)
        + print(391, 72, -6, 0.91, "flower") + chest(351, 183, 97)
        + volumes(358, 182, 7) + nightWindow(567, 4, 1.08, "sky") + curtains(567, 0)
        + chair(524, 189, 1.09) + chest(689, 161, 253) + bedsideLamp(848, 153, 1.18)
        + volumes(727, 159, 5) + mobile(739, 64, 0.85) + houseplant(918, 157, 0.55)
        + vine(675, -5, 14), [[124, -6, 32], [351, 2, 18], [658, -5, 23], [958, -4, 43]]);
}

function lookingGlass(x, y) {
    const ovalFrame = oval(0, 1, 87, 80, ink) + oval(0, 0, 83, 77, "#ac655a")
        + oval(0, 0, 77, 71, ink) + oval(0, 0, 74, 68, "mirrorGlass");
    const sheen = cut("sheen", oval(0, 0, 73, 68, ink),
        fade(0.18, path("M-81 3L-14 -80H15L-75 37ZM-65 45L30 -75H38L-60 50ZM-12 70L80 -46V-26L0 70Z", lemon))
        + star(-42, -18, 9) + star(-29, -29, 4) + star(44, 22, 5));
    return place(x, y, ovalFrame + sheen + repeat(17, i => {
        const angle = (i / 16 * 1.45 - 1.225) * Math.PI;
        return light(80 * Math.cos(angle), 74 * Math.sin(angle), 2.6);
    }));
}

function perfume(x, y, shade, scale) {
    return place(x, y, dot(0, -46, 7, "#bc7381") + dot(-2, -48, 2.8, lemon)
        + box(-8, -41, 16, 8, ink, 3) + box(-7, -40, 14, 4, gold, 2)
        + path("M-7 -34C-30 -20 -21 -5 -9 0H9Q33 -16 7 -34Z", shade, ink, 2)
        + line("M-8 -28Q-14 -24 -14 -17", "#ffdaa2", 2.5) + star(2, -16, 9, lemon), 0, scale);
}

function vanity() {
    return passage("wall", print(104, 71, 6, 1.05) + chest(49, 175, 112) + houseplant(97, 174, 0.71)
        + lookingGlass(335, 101) + chest(165, 169, 325)
        + bedsideLamp(215, 163, 0.83) + perfume(286, 167, "#bc677d", 0.87)
        + perfume(323, 167, "#4293a3", 0.71) + perfume(371, 167, "#9275ac", 1.09)
        + jar(417, 167, "#de8f62") + jar(449, 167, "#629b98", 0.8)
        + chair(421, 214, 0.84) + bookcase(507, 46) + mobile(689, 83, 1)
        + chest(650, 180, 284) + volumes(680, 179, 11) + houseplant(868, 177, 1.13)
        + vine(476, -2, 9) + vine(928, -1, 14),
        [[178, -4, 32], [406, -1, 17], [576, -9, 30], [806, -3, 33], [951, -2, 13]]);
}

function telescope(x, y) {
    const tube = box(-74, -14, 145, 28, ink, 2) + box(-71, -11, 138, 21, "copper")
        + box(-85, -8, 16, 16, ink) + box(-90, -12, 7, 24, "#b16b5c", 3)
        + box(59, -20, 15, 40, ink, 3) + box(63, -18, 7, 37, gold, 2)
        + oval(74, 0, 8, 20, ink) + oval(75, -1, 5, 16, "screen") + star(76, -7, 6)
        + repeat(3, i => box(-63 + i * 47, -15, 6, 30, "#65334d", 2));
    const legs = "M-56 153L0 0L56 153M0 0V153";
    return place(x, y, line(legs, ink, 10) + line(legs, "#995056", 5)
        + place(0, 0, tube, -28) + dot(0, 2, 14, ink) + dot(0, 2, 10, "#c77552")
        + star(0, 2, 8, lemon));
}

function planet(x, y, size, color, ring = false) {
    const orbit = ring ? line("M-22 -4C-61 2 62 21 22 -5", "#ffd280", 3.6) : "";
    return line(`M${x} 0V${y}`, "#c9988d")
        + place(x, y, dot(0, 0, 23, ink) + dot(0, 0, 21, color)
            + fade(0.2, path("M-21 -3Q-8 2 18 -8L21 -3Q12 3 -21 1M-17 10Q0 13 20 4L16 12Q7 19 -13 16", ink))
            + star(-10, -9, 5) + orbit, -25, size);
}

function observatory() {
    return passage("wall", nightWindow(260, -17, 1.44, "sky") + telescope(181, 104)
        + planet(64, 54, 0.68, "cap") + planet(416, 79, 1.09, "cushion", true)
        + planet(486, 49, 0.6, "screen") + planet(522, 91, 0.42, "copper")
        + chest(397, 161, 151) + volumes(430, 160, 10)
        + mobile(651, 88, 1.23) + clock(773, 72, 0.95) + bookcase(819, 43)
        + standingLamp(582, 115) + houseplant(732, 237, 1.05) + vine(803, -1, 15),
        [[122, -6, 16], [360, -8, 24], [620, 2, 18], [937, -5, 37]]);
}

function inkwell(x, y) {
    const feather = path("M0 -18Q-23 -57 -58 -78Q-63 -50 -47 -37L-55 -39Q-42 -17 0 -18Z", "pillow", ink, 2)
        + line("M0 0Q-10 -33 -52 -67", "#f3c895", 2);
    return place(x, y, feather + box(-15, -16, 30, 16, ink, 5) + box(-11, -21, 22, 8, ink, 2)
        + box(-10, -20, 20, 3, gold) + star(2, -9, 5));
}

function study() {
    const papers = repeat(4, i => place(441 - i * 6, 157 - 6 * i,
        box(-39, 0, 82, 7, "#854257", 3) + box(-37, 1, 77, 4, "#d6a687"), 4 - i * 2));
    return passage("wall", bookcase(62, 44) + place(327, 44, mirror(bookcase(0, 0))) + clock(383, 68, 0.9)
        + print(455, 66, -7, 1) + print(524, 51, 5, 0.62, "flower")
        + chest(342, 165, 303) + papers + inkwell(537, 164) + bedsideLamp(597, 158, 0.98)
        + chair(406, 205, 1.03) + nightWindow(752, 12, 0.95, "dusk") + curtains(752, 2)
        + houseplant(896, 237, 1.32) + vine(336, -8, 11) + vine(843, -4, 8),
        [[210, -5, 27], [389, 2, 21], [591, -13, 26], [801, -1, 17], [963, -3, 34]]);
}

function vinyl(x, y, size = 1, color = gold) {
    return place(x, y, dot(0, 2, 33, ink) + dot(0, 0, 31, "#3e2a47")
        + repeat(5, i => dot(0, 0, 29 - i * 3, i % 2 ? "#392746" : "#272341"))
        + fade(0.23, path("M-25 -14L-17 -24L20 21L8 27", "#fbc3a1"))
        + dot(0, 0, 11, color) + dot(0, 0, 3.2, ink), 0, size);
}

function gramophone(x, y) {
    const throat = "M45 -34C89 -55 47 -79 27 -79Q-4 -78 -17 -98";
    const horn = path("M30 -73Q-10 -63 -55 -38L-83 -117Q-42 -127 3 -99Q15 -91 35 -86Z", "copper", ink, 3)
        + line("M29 -80Q-15 -85 -69 -47M23 -84Q-17 -107 -78 -100", "#eeac63", 2)
        + place(-66, -80, oval(0, 0, 28, 48, ink) + oval(0, 0, 26, 46, "#ef9a51")
            + oval(0, 0, 22, 41, "horn") + oval(9, 5, 9, 16, "#613142")
            + line("M-16 -22Q-10 -42 3 -37", "#ffe08d", 3), -21);
    return place(x, y, dot(-58, -79, 96, "glowAmber") + line(throat, ink, 18)
        + line(throat, "#e98a4c", 12) + horn + box(-75, -33, 157, 33, ink, 6)
        + box(-72, -30, 151, 26, "#a44c4b", 5) + box(-67, -25, 141, 16, "#622f42", 4)
        + star(0, -17, 8, gold) + oval(-10, -34, 51, 9, ink) + oval(-10, -35, 15, 4, "#db7758")
        + line("M55 -35L53 -50L14 -41L11 -35", "#e6b583", 4));
}

function speaker(x, y) {
    const driver = (r, cy) => dot(0, cy, r, ink) + dot(0, cy, r - 4, "#534363")
        + dot(0, cy, r - 7, "#362b4c") + dot(0, cy, r * 0.42, ink) + dot(-3, cy - 3, r * 0.17, "#996877");
    return place(x, y, box(-42, -141, 84, 142, ink, 7) + box(-38, -137, 76, 133, "#884554", 6)
        + box(-33, -133, 66, 125, "#512e48", 4) + driver(21, -106) + driver(31, -50));
}

function listeningRoom() {
    return passage("loungeWall", vinyl(107, 73, 0.88) + vinyl(186, 51, 0.69, "#6faba8")
        + houseplant(115, 237, 1) + chest(211, 184, 427) + speaker(265, 182)
        + gramophone(438, 182) + speaker(582, 182) + vinyl(485, 63, 0.79, "#e4756c")
        + nightWindow(786, 15, 1.06, "dusk") + chair(726, 189, 0.88)
        + standingLamp(893, 109) + vine(658, -3, 14),
        [[158, -5, 26], [353, 0, 28], [552, -5, 22], [768, -8, 21], [977, 2, 37]]);
}

function flowers(x, y, scale, shade = "#ee8a76") {
    const bloom = repeat(5, i => place(0, 0, oval(0, -9, 6, 9, shade), 72 * i))
        + dot(0, 0, 7, "#b85a53") + dot(0, -1, 5, "#ffdc92");
    return place(x, y, line("M-37 -65Q-3 -71 0 0Q5 -59 36 -66M0 -6V-95", "#285359", 5)
        + path("M0 -37Q-38 -54 -34 -41Q-25 -19 0 -30M0 -20Q9 -45 28 -37Q27 -21 0 -20", "#43938a", ink)
        + place(-35, -68, bloom, 18, 0.85) + place(37, -67, bloom, -15) + place(0, -92, bloom, -4, 1.2)
        + path("M-21 -22H22L15 0H-15Z", "#c76656", ink, 2)
        + box(-24, -27, 48, 9, "#ec9764", 3) + star(0, -10, 6), 0, scale);
}

function greenhouse() {
    return passage("loungeWall", nightWindow(200, -9, 1.23, "dusk") + nightWindowSide()
        + houseplant(76, 237, 1.29) + chest(129, 180, 339) + flowers(182, 178, 0.73)
        + houseplant(282, 176, 1.06) + flowers(392, 178, 1.08, "#f1af53")
        + standingLamp(482, 87) + chair(536, 189, 1.08) + houseplant(662, 237, 1.46)
        + chest(712, 172, 227) + flowers(777, 170, 0.94, "#c88bcd") + houseplant(875, 167, 1.12)
        + vine(310, -3, 13) + vine(332, -8, 9) + vine(346, -2, 6) + vine(588, -4, 9)
        + vine(745, -7, 11) + vine(906, -3, 12),
        [[155, 0, 26], [328, -6, 14], [508, -12, 21], [739, -3, 30], [960, -6, 17]]);
}

function nightWindowSide() {
    const panes = repeat(4, i => box(12 + 74 * i, 0, 6, 151, "#38284b"));
    return place(555, 5, box(0, 0, 315, 157, ink, 6) + box(4, 3, 307, 147, "dusk", 4)
        + repeat(48, i => star(8 + i * 197 % 298, 7 + i * 51 % 118, 1.7 + i % 2))
        + path("M4 131L88 85L161 120L260 73L310 112V151H4Z", "#534169") + panes
        + box(0, 70, 314, 6, ink) + ledge(-6, 146, 322));
}

function aquarium(x, y) {
    const fish = (shade) => path("M-12 -3Q4 -20 23 0Q7 19 -12 3L-24 10L-21 -10Z", shade, ink, 1.7)
        + dot(13, -2, 2.2, ink) + path("M-1 -8Q9 -1 0 9L4 9Q13 -2 4 -10Z", "#ffe9a7");
    const weeds = repeat(8, i => place(26 + 33 * i, 117,
        path("M0 0Q-20 -17 -12 -42Q1 -27 0 -7Q6 -40 23 -44Q19 -12 0 0", i % 2 ? "#224762" : "#387d7d"), 0, 0.45 + i % 3 * 0.36));
    const bubbles = repeat(12, i => dot(14 + (i * 69) % 279, 22 + (i * 47) % 71, 2 + i % 3, "#a2d5cb"));
    return place(x, y, box(0, 0, 309, 136, ink, 9) + box(6, 11, 297, 110, "tank", 5)
        + line("M7 17H302", "#a6facc", 2) + weeds + fade(0.56, bubbles)
        + place(97, 54, fish("#fc845f"), -8, 1.17) + place(224, 71, mirror(fish(gold)), 13, 0.92)
        + place(255, 50, mirror(fish(gold)), 18, 0.68)
        + fade(0.13, path("M6 44L29 12H62L6 88M9 121L93 12H99L15 121", "#ddffff"))
        + box(-3, 0, 314, 9, "#503854", 3) + box(-3, 122, 314, 9, "#59405d", 3));
}

function playroom() {
    return passage("loungeWall", chest(53, 178, 377) + aquarium(86, 42) + houseplant(69, 175, 0.6)
        + vine(395, -3, 10) + vine(416, -3, 6) + bookcase(456, 39) + mobile(662, 61, 0.72)
        + chair(665, 181, 0.91) + chest(738, 167, 201) + television(773, 81)
        + jar(917, 164, "#845995", 0.79) + vine(728, 1, 9) + vine(928, -4, 14),
        [[156, 0, 26], [375, -7, 26], [510, 1, 21], [738, -6, 23], [961, -4, 25]]);
}

function fireplace() {
    const fire = path("M-53 0Q-69 -19 -39 -51Q-38 -22 -28 -25Q-7 -46 -11 -87Q12 -78 24 -27Q39 -34 41 -56Q66 -20 49 0Z", "fire")
        + path("M-33 0Q-39 -11 -22 -26Q-20 -14 -13 -14Q2 -24 -1 -47Q21 -28 28 0Z", "#fff7a9");
    const bricks = repeat(4, row => repeat(5, i => box(3 + i * 47, 4 + row * 26, 45, 24,
        ["#633650", "#84404f", "#69364a"][(row + i * 2) % 3], 3)));
    const hearth = box(0, 0, 240, 152, ink, 3) + bricks + ledge(-11, -4, 262)
        + path("M35 130V67C35 -6 205 -6 205 67V130Z", "#241933", "#985055", 5)
        + oval(120, 90, 129, 101, "glowAmber") + place(120, 120, fire)
        + line("M48 119H190M64 108L69 124M176 108L170 123", ink, 8);
    return passage("loungeWall", place(140, 99, hearth) + clock(258, 52, 0.91)
        + flowers(162, 94, 0.53) + jar(337, 93, "#c3745f") + houseplant(84, 237, 1.09)
        + bookcase(422, 50) + standingLamp(610, 87) + print(713, 62, 7, 0.76, "flower")
        + print(816, 58, -6, 0.95) + sofa(789, 176)
        + vine(387, -7, 11) + vine(924, -4, 15),
        [[201, -9, 26], [340, -5, 14], [575, -9, 30], [811, -7, 26], [963, 0, 23]]);
}

function bench(x, y, count) {
    const panel = box(0, 0, 106, 115, "#1b3250", 2) + box(5, 8, 99, 103, "#345066", 6)
        + box(10, 13, 89, 96, "#203453", 4) + box(34, 21, 41, 6, "#a0645e", 3);
    return place(x, y, repeat(count, i => place(106 * i, 0, panel)) + ledge(-2, -4, count * 106 + 4));
}

function fruitBowl(x, y, scale) {
    const fruit = repeat(5, i => place(-29 + i * 14, -29 + (i % 2) * 9,
        line("M0 -8L-4 -19", ink, 2) + path("M-3 -11Q0 -22 12 -18Q9 -10 -3 -11", "#68ac78", ink)
        + dot(0, 0, 13, ink) + dot(0, -1, 12, ["#ff9460", "#efc558", "#df5356", "#ff9252", "#8ab771"][i])
        + dot(-4, -6, 3, lemon), i % 2 ? 25 : -17));
    return place(x, y, fruit + path("M-47 -24Q-42 0 -17 0H17Q43 0 47 -24Z", "bowl", ink, 2)
        + line("M-44 -19H44", gold, 3) + star(0, -10, 7), 0, scale);
}

function pantry() {
    return passage("tiles", cupboard(56, 38, false) + bench(295, 169, 3) + clock(374, 65, 0.96)
        + fruitBowl(385, 163, 1.07) + pendant(484, 41, 0.83) + houseplant(527, 161, 0.78)
        + jar(584, 163, "#cd8460") + place(859, 38, mirror(cupboard(0, 0, false)))
        + houseplant(904, 237, 1.02) + vine(872, -6, 8) + vine(306, 0, 13),
        [[141, -5, 26], [286, 2, 27], [525, -9, 21], [744, -5, 30], [986, -9, 22]]);
}

function cup(x, y, scale, shade = "#ce6266") {
    const steam = repeat(2, i => place(-10 + i * 20, -54,
        fade(0.46, line("M0 0C-19 -15 16 -17 0 -35", "#ffeec0", 3))));
    return place(x, y, line("M25 -36C71 -50 55 -9 27 -13", ink, 12)
        + line("M25 -36C71 -50 55 -9 27 -13", shade, 7)
        + oval(0, -2, 44, 6, ink) + oval(0, -4, 42, 5, "#748d9c")
        + path("M-33 -43Q-37 1 0 -4Q37 1 33 -43Z", shade, ink, 2)
        + oval(0, -43, 34, 8, "#eace95") + oval(0, -43, 31, 6, "#7d4144")
        + line("M-15 -44Q-1 -38 17 -44", "#c48b6b", 2) + star(0, -22, 13, lemon) + steam, 0, scale);
}

function pancakes(x, y, scale) {
    const stack = repeat(4, i => place(i % 2 * 4, -12 - 10 * i,
        box(-47, -6, 94, 15, ink, 7) + box(-45, -6, 90, 12, "#d9774e", 6)
        + oval(0, -4, 45, 6, "#f6b666")));
    return place(x, y, oval(0, 0, 57, 7, ink) + oval(0, -3, 54, 7, "#74ada1")
        + stack + path("M-44 -47Q0 -56 46 -47Q55 -42 23 -41Q14 -41 16 -23Q14 -10 8 -23Q10 -40 -3 -40Q-32 -38 -44 -47", "#ae4e41")
        + box(-13, -58, 24, 12, "#ffda70", 3) + box(-12, -57, 22, 4, lemon, 2), 0, scale);
}

function breakfast() {
    return passage("tiles", nightWindow(196, -3, 1.06, "dawn") + bench(42, 182, 5)
        + flowers(91, 176, 0.74, "#ffbb68") + cup(207, 176, 1.14, "#498d93") + pancakes(365, 173, 1.29)
        + cup(487, 176, 0.91) + pendant(360, 48, 0.9) + print(511, 56, 6, 0.74, "flower")
        + fridge(598, 35) + bench(756, 161, 2) + fruitBowl(824, 155, 1) + jar(910, 155, "#ac6550", 1.2)
        + clock(858, 61, 0.98) + vine(779, -2, 9) + vine(290, -5, 8),
        [[196, -7, 25], [358, -6, 20], [620, -9, 26], [821, -8, 29], [964, -4, 24]]);
}

function mixer(x, y) {
    const whisk = line("M-27 -85V-63Q-50 -49 -27 -30Q-4 -49 -27 -63V-30", "#89b5b1", 3);
    return place(x, y, box(-76, -14, 145, 15, ink, 7) + box(-72, -13, 136, 9, "#cd5c57", 4)
        + box(16, -87, 49, 76, ink, 13) + box(19, -89, 43, 77, "cap", 11) + whisk
        + box(-64, -116, 130, 40, ink, 20) + box(-61, -113, 124, 33, "cap", 17)
        + box(-49, -108, 69, 5, "#ffa672", 2) + dot(42, -96, 11, ink) + dot(42, -97, 7, gold)
        + path("M-68 -49H13Q12 -11 -27 -12Q-60 -10 -68 -49", "bowl", ink, 2.5)
        + box(-70, -50, 86, 6, "#afe3cf", 3) + line("M-58 -39L-51 -27", "#b9e4cf", 5));
}

function cake(x, y, scale) {
    const tier = (width, h) => box(-width, -h, 2 * width, h, "#b56258", 5)
        + box(-width + 2, -h / 2, 2 * width - 4, h / 5, "#ffce9c")
        + box(-width - 1, -h, 2 * width + 2, 10, "#ffac9b", 4)
        + repeat(7, i => dot(width * (-0.85 + i * 0.28), -h + 9, width / 7, "#ffac9b"));
    return place(x, y, oval(0, 0, 76, 7, "#6a929a") + tier(63, 39) + place(0, -38, tier(41, 35))
        + repeat(5, i => place(i * 16 - 32, -79, dot(0, 0, 8, "#d24e54") + dot(-2, -3, 2, lemon)))
        + line("M0 -83V-99", "#ffb151", 6) + light(0, -106, 4));
}

function bakehouse() {
    return passage("tiles", pans(75, 34) + bench(36, 179, 5) + jar(84, 173, "#e8ba7d", 1.27)
        + jar(131, 173, "#ba8357") + mixer(300, 172) + fruitBowl(462, 172, 1.12)
        + pendant(455, 56, 0.85) + cupboard(590, 49, false)
        + standingLamp(875, 91) + vine(552, -4, 12) + vine(934, -6, 10),
        [[222, -4, 23], [399, -5, 24], [628, -6, 32], [812, -8, 27], [969, -2, 18]]);
}

function conservatory() {
    return passage("tiles", nightWindow(261, -24, 1.32, "dawn") + bench(56, 187, 8)
        + houseplant(104, 180, 1.05) + cake(260, 176, 1.15)
        + duck(386, 181, 1.28) + duck(428, 181, 0.69) + duck(463, 181, 0.56)
        + flowers(544, 179, 0.95, "#ffc171") + kettle(687, 173) + fruitBowl(812, 178, 1.08)
        + pendant(455, 56, 0.91) + print(786, 61, -8, 0.84, "flower") + houseplant(888, 178, 0.92)
        + vine(128, -4, 7) + vine(391, -5, 10) + vine(583, -5, 8) + vine(923, -2, 7),
        [[183, 0, 33], [382, -7, 19], [605, -7, 30], [798, -5, 19], [971, -3, 27]]);
}

// Polished tile, brass fittings and a shell motif tie the five bays together.
// The far wall stays cool and the pool of light hangs above the walking lane.
function bathShell(x, y, size, tint) {
    return place(x, y, path("M-5 10Q-19 1 -15 -4Q-14 -8 -10 -7Q-9 -13 -5 -11Q0 -16 5 -11Q10 -13 11 -7Q18 -7 16 -1Q15 3 5 10Z", tint, ink, 1.4)
        + line("M-3 8L-11 -5M-1 8L-5 -9M1 8L5 -9M3 8L11 -5", "#b26c63", 1.4)
        + oval(0, 9, 6, 2.5, "#f5ae79") + dot(0, 6, 3.1, lemon), 0, size);
}

function bathBay(tint, scene) {
    const glaze = ramp("bathGlaze", "#162844", tint, "#245268", "#232242")
        + ramp("bathChina", "#9dd6c8", "#5597a4", "#315774", "#243658")
        + ramp("bathFoam", "#bae7d5", "#79bbbf", "#708cb9")
        + ramp("bathBrass", "#ffd891", "#d28054", "#883c51")
        + ramp("bathGlass", "#21477a", "#529ab4", "#a698b2", "#5b6894");
    const grout = repeat(7, row => {
        const seam = line("M0 0H960", "#102944", 2) + line("M0 1.8H960", "#72c7bc", 0.7);
        const tile = line("M0 1V41", "#0d2c48", 1.8) + path("M2 35V3H45L5 5Z", "#77cfbe");
        return place(0, 6 + 42 * row, seam + repeat(16, i => place(60 * i + 30 * (row % 2), 0, tile)));
    });
    const mosaic = box(0, 14, 960, 20, "#1a3651") + repeat(48, i => place(i * 20, 15,
        path("M0 0Q10 2 10 15Q10 2 20 0M0 7Q5 10 6 18H0M20 7Q15 10 14 18H20", "#478698")
        + dot(10, 15, 1.5, "#e9ad7b")));
    const pier = box(0, 0, 24, 270, ink) + box(2, 0, 19, 270, "#205169")
        + box(5, 0, 3, 270, "#54909a") + box(15, 0, 3, 270, "#15334f")
        + box(0, 15, 26, 14, "bathBrass", 3) + box(0, 176, 26, 10, "#763e4f", 3)
        + bathShell(12, 84, 0.62, gold) + vine(26, -8, 8, 0.84);
    return `<defs>${glaze}</defs>` + box(0, 0, 960, 270, "bathGlaze") + fade(0.39, grout)
        + fade(0.52, mosaic) + scene + pier;
}

function bathPearl(x, y, scale = 1) {
    const cage = dot(0, 19, 14, ink) + dot(0, 19, 11, "bathBrass") + box(-3, 10, 6, 18, gold);
    return place(x, y, dot(0, 0, 88, "glowAmber") + cage
        + dot(0, -3, 17, "#a55854") + dot(0, -4, 15, "shade") + dot(-5, -10, 4, lemon)
        + bathShell(0, 12, 1, "#ffca81") + fade(0.45, dot(0, -5, 46, "glowMoon")), 0, scale);
}

function bathBubbles(x, y, scale = 1) {
    const bubble = fade(0.25, dot(0, 0, 10, "bathGlass"))
        + line("M-9 4A10 10 0 1 1 -3 9.5", "#82d4de", 0.9)
        + line("M-7 -2Q-6 -6 -2 -7", "#cbf4ec", 2) + dot(2, -7, 1, lemon)
        + line("M3 7Q6 6 7 3", "#e9a5bb", 1.5);
    return place(x, y, place(0, 0, bubble) + place(-19, -18, bubble, -18, 0.61)
        + place(7, -38, bubble, 13, 0.44) + star(14, -12, 3) + star(-7, -27, 2), 0, scale);
}

function bathSuds(x, y, size) {
    return place(x, y, path("M-56 6Q-56 -6 -46 -5Q-44 -19 -27 -13Q-13 -33 2 -17Q21 -27 22 -11Q39 -14 40 -5Q53 -7 55 6Z", "bathFoam")
        + path("M-46 -5Q-43 -18 -27 -13Q-13 -33 2 -17Q-17 -23 -23 -9Q-38 -14 -46 -5M9 -17Q19 -16 20 -9L14 -12Z", "#d9ebd3")
        + dot(-19, -5, 4, "#9ed8d4") + dot(21, -1, 2, "#b8d6dc"), 0, size);
}

function bathBottle(x, y, color, size = 1, pump = true) {
    const cap = pump ? line("M0 -49V-64H15L19 -61M-6 -64H0", ink, 5)
        + line("M0 -50V-64H15L19 -61M-6 -64H0", gold, 2.5) + box(-8, -57, 16, 10, "#57324b", 2)
        : box(-9, -56, 18, 9, "#412445", 3) + box(-8, -55, 16, 5, gold, 2);
    const label = oval(0, -22, 11, 14, "#ede2b2") + dot(-4, -23, 1.5, ink) + dot(4, -23, 1.5, ink)
        + line("M-2 -19Q0 -16 2 -19", ink, 1.3) + path("M0 -27Q-4 -32 -6 -28Q-3 -25 0 -27Q3 -33 6 -30Q5 -26 0 -27", "#379780");
    return place(x, y, cap + path("M-7 -49H7V-44Q16 -42 16 -34V-7Q16 0 9 0H-9Q-16 0 -16 -7V-34Q-16 -43 -7 -44Z", color, ink, 2)
        + box(-8, -51, 16, 3, "#ffca85", 1) + line("M-12 -26V-34Q-12 -39 -7 -40", "#ffd7ad", 2.2)
        + fade(0.2, path("M6 -42Q15 -41 15 -34V-7Q15 -1 10 -1H-10Q-13 -1 -14 -5Q12 0 10 -15V-37Z", ink))
        + label, 0, size);
}

function bathTowel(x, y, color, size = 1) {
    return place(x, y, path("M-41 0Q-40 -8 -30 -7H27Q38 -8 39 2L42 77Q29 84 12 79Q2 85 -14 80Q-30 85 -33 78L-35 0Z", color, ink, 2)
        + path("M-26 -3Q-17 0 -19 35L-16 79L-28 80ZM25 -5Q35 0 31 30L38 76L28 78Z", "#76365b")
        + line("M-32 64Q-16 70 -12 66Q3 70 14 65Q30 70 40 64M-31 71Q-17 76 -12 72Q0 77 14 71Q30 76 39 71", "#e9a478", 2)
        + line("M-37 -2Q-37 -5 -30 -5H21", "#f2a183", 2.3)
        + bathShell(5, 42, 0.68, "#edaf87"), 0, size);
}

function bathTap(x, y, size) {
    const crook = "M0 -3V-51C0 -106 84 -105 84 -53";
    const valve = line("M-51 -23H0M-31 -23V-42M-44 -39H-18", ink, 10)
        + line("M-51 -23H0M-31 -23V-42M-44 -39H-18", "#bd6857", 6)
        + line("M-48 -25H-8M-44 -41H-18", gold, 2) + dot(-31, -39, 7, ink) + dot(-31, -40, 5, "#ee815c");
    return place(x, y, valve + line(crook, ink, 22) + line(crook, "#9a5056", 17)
        + line("M-2 -8V-51C-2 -106 86 -107 86 -54", "#df845b", 10)
        + line("M-6 -20V-50Q-5 -91 38 -94M47 -94Q68 -92 81 -76", "#ffce8a", 3)
        + box(71, -61, 26, 18, ink, 4) + box(73, -59, 22, 11, "bathBrass", 2)
        + box(76, -58, 4, 9, lemon, 2) + box(-19, -14, 38, 16, ink, 5)
        + box(-17, -13, 34, 10, "bathBrass", 4) + star(18, -89, 6), 0, size);
}

function bathroom() {
    const tub = path("M62 150H604Q593 251 528 262H134Q75 244 62 150Z", "bathChina", ink, 4)
        + oval(332, 149, 278, 23, ink) + oval(332, 148, 274, 20, "#87bab4")
        + oval(332, 150, 260, 17, "#38778b") + oval(332, 152, 251, 12, "#579eaa");
    const bubbles = bathBubbles(201, 117, 0.55) + bathBubbles(282, 76, 1.1)
        + bathBubbles(408, 96, 1.4) + bathBubbles(474, 57, 0.74);
    const suds = bathSuds(132, 147, 1.32) + bathSuds(234, 147, 1.04) + bathSuds(353, 150, 1.44)
        + bathSuds(475, 147, 1.33) + bathSuds(550, 150, 0.86)
        + duck(304, 143, 1.57, -5) + duck(365, 145, 0.87, 8) + duck(400, 145, 0.61, -5)
        + bathSuds(265, 152, 0.72) + bathSuds(339, 154, 0.66) + bathSuds(435, 155, 0.73);
    const lip = path("M53 149Q340 163 609 149Q617 149 613 163Q313 182 53 163Q43 158 53 149", "bathChina", ink, 2.4)
        + line("M61 152Q330 165 605 152", "#b2dfcc", 2.2) + bathTowel(507, 158, "cloth", 1.14);
    return bathBay("#26778a", nightWindow(693, 8, 0.95, "sky")
        + bathPearl(75, 71, 0.82) + bathPearl(528, 67)
        + bench(598, 167, 3) + houseplant(666, 159, 0.81) + bathBottle(743, 163, "#b85b79", 1.18)
        + bathBottle(784, 163, "#499e98", 0.87, false) + jar(812, 162, "#dd835a", 0.8)
        + print(868, 63, -7, 0.93, "flower") + houseplant(896, 196, 0.87)
        + tub + bathTap(151, 141, 1) + bubbles + suds + lip
        + vine(117, -5, 6) + vine(457, -3, 8) + vine(581, -14, 14) + vine(820, -3, 9)
        + fairyLights(-4, [[151, -6, 18], [354, -10, 40], [586, -8, 29], [791, 0, 21], [969, -5, 28]]));
}

function bathMirror(x, y) {
    const arch = "M-110 148V78C-110 -20 110 -20 110 78V148Z";
    const bulbs = repeat(11, i => light(117 * Math.cos(i * Math.PI / 10), 76 - 79 * Math.sin(i * Math.PI / 10), 3.25));
    const glass = cut("bathReflection", path(arch, ink), path(arch, "bathGlass")
        + fade(0.38, place(48, 58, mirror(bathPearl(0, 0, 0.85))) + vine(-26, -10, 9, 0.84))
        + fade(0.18, path("M-121 93L-27 -8H-2L-118 123M-120 131L6 -8H13L-120 138M-66 155L93 -9H114L-42 155M51 155L125 74V81L60 155", "#daf4ec"))
        + star(-68, 62, 8) + star(-56, 51, 4) + star(91, 107, 4));
    return place(x, y, path(arch, ink, ink, 25) + path(arch, ink, "#a85956", 19)
        + path(arch, ink, gold, 12) + path(arch, ink, "#673347", 9) + glass
        + bulbs + repeat(6, i => light(i % 2 ? 117 : -117, 95 + Math.floor(i / 2) * 21, 3.25))
        + bathShell(0, 1, 1.18, "#ffbe74"));
}

function bathBrushes(x, y) {
    const brush = color => box(-4, -94, 8, 88, ink, 4) + box(-2.4, -92, 4.8, 85, color, 3)
        + repeat(6, i => box(-10, -91 + i * 3.3, 9, 2.6, "#c1e0d0", 0.7));
    return place(x, y, place(0, 0, brush("#f88e72"), -16) + place(0, 0, mirror(brush("#5bd0c9")), 13)
        + path("M-21 -43H21L17 0H-17Z", "bathChina", ink, 2.2)
        + line("M-20 -37H20", "#a8dbbd", 3) + bathShell(0, -19, 0.73, gold));
}

function bathroom2() {
    const counter = bench(81, 181, 8) + bathBrushes(262, 171)
        + bathBottle(176, 175, "#db7477", 1.43) + bathBottle(213, 175, "#448996", 1.02, false);
    const basin = bathTap(355, 149, 0.6)
        + path("M263 150Q275 198 393 196Q503 195 521 150Z", "bathChina", ink, 3)
        + oval(392, 149, 128, 12, "#b2d6c2") + oval(392, 149, 113, 8, "#386784")
        + oval(392, 152, 93, 5, "#669eae") + line("M285 167Q350 182 414 178", "#86beba", 3);
    const swivel = box(729, 104, 9, 65, "#b1665e") + oval(734, 170, 34, 6, "bathBrass")
        + dot(734, 91, 56, ink) + dot(734, 91, 53, "bathBrass") + dot(734, 91, 47, "#673347")
        + dot(734, 91, 44, "bathGlass") + line("M700 99L739 57M707 111L749 67", "#98c3ce", 4)
        + star(753, 98, 8) + star(766, 88, 3);
    return bathBay("#456b92", print(157, 49, -9, 0.81) + bathMirror(391, 18)
        + bathPearl(592, 67, 1.14) + counter + basin + swivel
        + houseplant(102, 176, 0.86) + perfume(556, 174, "#d67e63", 1.16)
        + jar(611, 173, "#ca8d68") + polish(655, 174, "#cb5972", 1.07)
        + perfume(798, 175, "#6cb6b2", 1.02) + flowers(874, 177, 1.14, "#fc8c77")
        + vine(202, -14, 10) + vine(537, -6, 7) + vine(844, -6, 9) + vine(912, -6, 14));
}

function bathShower() {
    const pipe = "M153 142V55Q153 20 188 20H269Q292 20 292 44";
    const bell = path("M-50 2Q-48 -10 -16 -20Q-14 -33 0 -32Q14 -33 16 -20Q47 -10 50 2Z", "bathBrass", ink, 2.8)
        + line("M-40 -4Q-31 -11 -11 -16M-5 -25H4", lemon, 2.6)
        + oval(0, 2, 53, 12, ink) + oval(0, 1, 50, 10, "#db8b66") + oval(0, 2, 46, 7, "#385069")
        + repeat(13, i => dot((i - 6) * 6.4, i % 2 ? 0 : 4, 1.4, "#96c0bf"));
    const control = box(107, 118, 92, 33, ink, 12) + box(110, 120, 86, 26, "bathChina", 10)
        + [124, 182].map((x, i) => dot(x, 134, 13, ink) + dot(x, 133, 10, "bathBrass")
            + dot(x, 132, 6, i ? "#60bdc0" : "#da535a") + dot(x - 2, 130, 1.8, lemon)).join("");
    const hose = "M153 141C150 227 48 207 72 118";
    return line(pipe, ink, 15) + line(pipe, "#b36958", 10) + line(pipe, "#efb173", 3)
        + line(hose, ink, 9) + line(hose, "#527d89", 5)
        + place(72, 125, box(-6, -37, 12, 39, ink, 3) + box(-4, -33, 8, 32, "bathBrass", 3)
            + oval(1, -44, 14, 19, ink) + oval(3, -44, 10, 16, "bathChina"), 21)
        + control + place(292, 64, bell);
}

function bathroom3() {
    const curtain = box(344, 4, 231, 8, ink, 3) + box(342, 5, 234, 4, gold, 2)
        + repeat(6, i => place(355 + i * 33, 0, box(8, 3, 12, 26, "#a16257", 6)
            + box(11, 7, 6, 18, "#213550", 3)
            + path("M-1 19Q12 12 33 20L37 231H-3Z", i % 2 ? "#75426a" : "#995574", ink, 2)
            + path("M1 21Q18 15 17 20L23 192L5 196Z", "cloth")
            + line("M2 35H31M2 42H32", "#d89483", 2)
            + bathShell(17, i % 2 ? 110 : 71, 0.58, "#efa279")));
    const glass = fade(0.15, path("M34 78L103 0H129L34 108M34 121L141 0H147L34 130M93 191L261 0H302L128 191", "#96f4f3"))
        + bathBubbles(251, 117, 0.72) + bathBubbles(318, 160, 0.61);
    const niche = box(589, 29, 233, 147, ink, 24) + box(592, 31, 227, 142, "#437c84", 22)
        + box(599, 38, 213, 127, "#193553", 16) + box(601, 50, 208, 107, "sofa", 10)
        + bathBottle(638, 156, "#ca6e64", 1.47) + bathBottle(694, 156, "#7967ba", 1.23, false)
        + bathBottle(730, 156, "#3a9093", 0.89) + duck(776, 154, 0.97, -4)
        + bathSuds(754, 156, 0.42) + line("M607 161H803", "#94bfaa", 3);
    return bathBay("#31888d", oval(277, 76, 172, 118, "glowTV") + bathShower() + glass + curtain
        + niche + vine(565, -7, 13) + vine(808, -6, 9) + bathPearl(892, 65)
        + houseplant(897, 233, 0.92));
}

function bathWasher() {
    const dial = dot(0, 0, 14, ink) + dot(0, -1, 11, "bathChina") + line("M3 -9L1 -4", lemon, 2.5);
    const controls = box(210, 55, 250, 46, "#317082", 10) + box(224, 66, 64, 21, ink, 4)
        + box(225, 66, 62, 13, "#84bbc1", 3) + place(333, 77, dial) + place(370, 77, dial)
        + box(399, 69, 43, 16, ink, 4) + repeat(4, i => dot(407 + i * 9, 77, 2.7, i ? "#4eb297" : gold));
    const glass = cut("bathDrum", dot(335, 171, 55, ink), dot(335, 171, 55, "#25305b")
        + path("M271 162Q304 138 332 169T406 154V226H270", "#9e5177")
        + path("M259 172Q302 160 333 185T407 153V231H259", "#456d9b")
        + bathSuds(314, 163, 0.61) + bathSuds(372, 175, 0.74)
        + bathBubbles(322, 144, 0.52) + fade(0.23, path("M280 163L342 101H366L277 193M287 195L375 106H383L290 203", "#a2fbe5")));
    return box(201, 48, 268, 226, ink, 18) + box(205, 51, 260, 224, "bathChina", 15) + controls
        + dot(335, 171, 69, ink) + dot(335, 170, 65, "#6799a6") + dot(335, 171, 59, ink) + glass
        + line("M286 132Q300 111 331 109", "#b1dcca", 3) + box(389, 149, 15, 45, "#335770", 7);
}

function bathroom4() {
    const socks = line("M438 -4Q700 97 966 0", "#cd9172", 2.5)
        + repeat(5, i => {
            const cloth = path("M-15 0H14V46Q14 64 -5 64H-32Q-50 55 -33 42L-15 39Z", ["#d87175", "#4eacab", "#de996b", "#7e6394", "#d87175"][i], ink, 2)
                + box(-17, 0, 33, 12, "#e0bd9b", 3) + box(-3, -5, 6, 13, "#985552", 1)
                + line("M-15 17H13", "#ddd4a1", 2.3) + star(0, 33, 7, "#f3d3a1");
            const t = 0.13 + 0.18 * i;
            return place(438 + 526 * t, 198 * t * (1 - t) - 4 * (1 - t), cloth, 16 * Math.sin(2 * i), i % 2 ? 0.84 : 1);
        });
    const wash = repeat(4, i => place(i * 38, i % 2 * 12, box(-39, -40, 78, 56, ink, 15)
        + box(-37, -38, 74, 51, i % 2 ? "cloth" : "cushion", 14), i * 31 - 40));
    const basket = path("M-24 -27Q55 -92 130 -25", "none", "#a96b5c", 9) + wash
        + path("M-40 -11H152L133 102H-20Z", "copper", ink, 3)
        + repeat(4, i => line(`M-33 ${3 + i * 9}H144`, "#883d50", 3))
        + box(-45, -17, 202, 15, ink, 6) + box(-43, -15, 198, 9, "#d8835e", 4)
        + bathTowel(90, -10, "duvet", 0.83);
    return bathBay("#475d84", bathWasher() + bathBottle(263, 48, "#d16b63", 0.79, false)
        + jar(413, 47, "#edb774", 0.84) + duck(318, 46, 1.08)
        + bathPearl(121, 58, 0.85) + box(53, 100, 128, 9, "bathBrass", 4)
        + bathTowel(112, 102, "cushion", 1.19) + socks + place(658, 174, basket)
        + houseplant(537, 225, 0.78) + houseplant(898, 216, 0.91)
        + vine(174, -4, 7) + vine(484, -7, 9) + vine(922, -3, 10));
}

function bathPort() {
    const view = cut("bathPorthole", dot(0, 0, 108, ink), box(-108, -108, 216, 216, "sky")
        + repeat(35, i => star(i * 47 % 208 - 104, i * 61 % 112 - 106, i % 3 + 0.8))
        + dot(-24, -39, 65, "glowMoon") + dot(-24, -39, 19, "#ffe6ae")
        + path("M-111 5L-67 -25L-31 1L20 -37L60 -21L105 -46V40H-111Z", "#524383")
        + path("M-110 -15L-60 11L-27 5L0 20L54 -16L112 5V54H-110Z", "#303166")
        + box(-108, 23, 216, 90, "bathGlass")
        + line("M-44 25H-9M-32 29H-3M-49 33H-17M-31 37H-12M-24 41H-8", "#e7ac92", 1.6)
        + path("M58 4Q76 -1 81 -32Q84 -10 117 -4V65H62Q80 33 44 26Z", "#24224c")
        + line("M-67 -96V93M66 -94V86M-118 15H118", "#35284e", 7)
        + line("M-68 -96V93M65 -94V86M-118 13H118", "#905878", 1.6));
    return place(510, 111, dot(0, 0, 176, "glowBlue") + dot(0, 0, 120, ink)
        + dot(0, 0, 117, "bathBrass") + dot(0, 0, 112, ink) + view);
}

function bathOrchid(x, y, size = 1) {
    const bloom = repeat(5, i => place(0, 0, oval(0, -8, i % 2 ? 9 : 5, 9, "#a74f79")
        + oval(1, -9, i % 2 ? 7.5 : 4.5, 8, i % 2 ? "#ffbaae" : "#ef8798"), i * 72))
        + path("M-7 1Q0 -6 7 1L1 10Z", "#ce466b") + dot(0, 1, 3.6, lemon);
    return place(x, y, line("M0 0Q-7 -145 77 -126M5 -81Q-14 -109 -34 -97", ink, 5)
        + line("M0 0Q-7 -145 77 -126M5 -81Q-14 -109 -34 -97", "#509784", 2)
        + place(-26, -99, bloom, -8) + place(16, -103, bloom, 6, 1.3)
        + place(47, -126, bloom, -12, 1.04) + place(78, -124, bloom, 36, 0.71)
        + path("M0 0Q-39 -12 -41 -53Q-7 -55 0 -5Q14 -57 62 -42Q49 -17 0 0", "leaf", ink, 2)
        + box(-25, -23, 50, 24, "copper", 9) + box(-28, -26, 56, 8, "#ec986c", 3), 0, size);
}

function bathroom5() {
    const spout = place(296, 112, box(-73, -2, 26, 70, "#396c60", 4) + box(-69, 12, 6, 57, "#729765")
        + place(0, 0, box(-93, -11, 93, 23, ink, 4) + box(-91, -9, 90, 19, "#799963", 4)
            + box(-88, -7, 82, 5, "#b7be76", 2) + box(-53, -11, 7, 23, "#375762", 2)
            + oval(0, 0, 7, 11, "#e0b375") + oval(0, 0, 5, 8, "#373350"), 19));
    const pool = box(64, 165, 826, 107, "#1a3053") + oval(483, 166, 404, 24, "#203956")
        + oval(482, 166, 390, 21, "#3d8393") + oval(482, 166, 325, 16, "glowTV")
        + line("M316 171H377M296 166H349M436 159H475M516 170H574M584 165H609", "#78b1b6", 1.9)
        + repeat(16, i => place(95 + i * 52, 178 + 9 * Math.sin(i / 4.8),
            oval(0, 0, 34, 12, ink) + oval(0, -2, 31, 9, i % 2 ? "#45637b" : "#3a4d67"), 6 * Math.sin(i)));
    const lantern = line("M0 -100V0", ink, 3) + dot(0, 18, 70, "glowAmber")
        + oval(0, 15, 21, 27, "shade") + box(-11, -14, 22, 6, "#733946", 2)
        + box(-11, 37, 22, 6, "#733946", 2) + line("M0 43V51", gold, 2) + star(0, 53, 5)
        + fade(0.52, line("M-16 0Q0 5 16 0M-20 11Q0 16 20 11M-19 24Q0 29 19 24", "#bd5757", 2));
    return bathBay("#225969", bathPort() + bathOrchid(99, 164, 0.89) + spout
        + place(782, 165, mirror(bathOrchid(0, 0))) + houseplant(870, 168, 0.92)
        + pool + duck(405, 164, 0.71, -6) + bathBubbles(337, 129, 0.68)
        + place(358, 42, lantern) + place(658, 25, lantern, 0, 0.79) + place(700, 53, lantern, 0, 0.63)
        + vine(185, -6, 7) + vine(612, -7, 10) + vine(917, -6, 13));
}

// The skyline warms towards the east. The dark roofs, balusters and top
// rail run across all five paintings. Each joint sits behind an iron post.
function balCity(zone, sky, landmark = "") {
    const colours = [
        ["#171847", "#36478d", "#8468ad", "#544475"],
        ["#1d2158", "#514a91", "#a06da5", "#664d89"],
        ["#272557", "#635097", "#c67f9e", "#695386"],
        ["#232858", "#695d99", "#dc8c94", "#735383"],
        ["#1b345d", "#546fa4", "#f9aa86", "#a86680"],
    ];
    const stars = repeat(125 - zone * 18, i => {
        const x = (i * 503.1 + zone * 57) % 962, y = (i * i * 3.2 + i * 81.3) % 104;
        return i % 12 ? dot(x, y, 0.35 + i % 4 / 5, "#bfdfff") : star(x, y, 2 + i % 5);
    });
    const clouds = repeat(7, i => {
        const shape = path("M-82 1Q-76 -3 -59 -3Q-49 -12 -31 -8C-18 -31 10 -24 16 -11Q35 -18 46 -6Q68 -7 80 1Z", "#f9bac9")
            + path("M-60 0Q-43 -7 -23 -4Q-7 -20 10 -8Q24 -12 37 -4L66 0M-30 6Q-17 3 45 5Q28 8 -30 6", "#cf8fbf")
            + line("M-75 1H31M38 1H66M-62 5H-44", "#ffd8ba", 1.3);
        return place(i * 162, 57 + (i * 37 + 21 * zone) % 56, shape, 0, 0.64 + i % 3 * 0.26);
    });
    const streets = repeat(3, layer => {
        const width = [21, 34, 51][layer], roof = ["#64578c", "#433e74", "#2a2a53"][layer];
        const face = ["#796699", "#53477e", "#33325f"][layer];
        return (layer === 1 ? landmark : "") + repeat(Math.ceil(960 / width) + 2, i => {
            const k = i + 7 * zone + layer * 4;
            const y = 115 + 27 * layer + Math.round(17 * Math.sin(37 * k) + 10 * Math.sin(8 * k));
            const eaves = k % 3 ? box(3, -5, 6, 6, roof) + box(1, -1, width - 2, 2, face)
                : path(`M-2 1L${width * 0.5} -12L${width + 2} 1Z`, roof);
            const mast = k % 5 ? "" : line("M8 0V-22M3 -17H13M6 -20H10", roof, 1.2)
                + dot(8, -22, 1.2, "#ffa1a0");
            const windows = repeat(12, j => {
                const on = (k * 17 + j * 7 + i * j) % 13;
                return on > 5 ? "" : box(3 + j % 3 * width * 0.27, 4 + Math.floor(j / 3) * 8,
                    width * 0.105, 3.5, ["#efaa83", "#efbf9f", "#b289b0", "#887cb4", "#8881b0", "#7878a8"][on], 0.6);
            });
            return place((i - 1) * width - 4 * layer, y, box(0, 0, width + 1, 190, roof)
                + box(0, 0, width * 0.28, 63, face) + eaves + mast + fade(layer === 2 ? 0.4 : 0.78, windows));
        });
    });
    const iron = repeat(20, i => place(i * 48, 173, box(-3, 0, 6, 92, ink)
        + box(-1, 0, 1.6, 82, "#705074") + line("M0 30Q24 -6 48 30M0 30Q24 66 48 30", ink, 3)
        + path("M24 21L31 30L24 39L17 30Z", "#533a61", ink, 2)));
    return `<defs>${ramp("balSky", ...colours[zone])}</defs>`
        + box(0, 0, 960, 182, "balSky") + fade(0.85, stars) + sky
        + fade(0.24 + 0.045 * zone, clouds) + streets + iron
        + box(0, 162, 960, 14, ink) + box(0, 163, 960, 7, "#684961")
        + box(0, 163, 960, 1.8, "#c47c78") + box(0, 168, 960, 1.6, "#473350");
}

function balPost(spans) {
    return fairyLights(-5, spans) + box(0, 0, 17, 270, ink)
        + box(2, 0, 11, 270, "#403360") + box(3, 0, 2, 270, "#846087")
        + [22, 159].map(y => box(0, y, 20, 10, ink, 2) + box(0, y + 2, 18, 4, "#995d65", 2)
            + dot(8, y + 4, 2, gold)).join("") + vine(15, -6, 9, 0.92);
}

// Macramé, glazed pots and trailing strings of hearts.
function balBasket(x, y, scale, glaze = "copper") {
    const leaves = repeat(9, i => place((i % 3 - 1) * 7, -3,
        path("M0 7C-24 -13 -8 -29 0 -44C13 -31 16 -9 0 7", "leaf", ink, 1.6)
        + path("M-1 4Q-10 -17 -1 -39Q-6 -16 -1 4", "#9dc581")
        + line("M-1 -5L6 -15M-3 -15L-8 -22", "#326367", 1.4),
        -86 + 22 * i, 0.77 + (i * 3 % 5) * 0.1));
    return place(x, y, line("M0 -160V-56M0 -56L-33 1M0 -56L33 1", ink, 3)
        + line("M0 -160V-56M0 -56L-33 1M0 -56L33 1", "#c29885", 1.2)
        + dot(0, -57, 4.2, ink) + dot(0, -57, 2.8, gold) + leaves
        + path("M-30 0Q-28 30 0 32Q28 30 30 0Z", glaze, ink, 2.2)
        + line("M-26 8L-14 21L0 8L14 21L26 8M-14 21L0 32L14 21", "#f1bd86", 1.7)
        + box(-33, -4, 66, 11, ink, 4) + box(-31, -3, 62, 7, "#b56466", 3)
        + box(-26, -2.5, 22, 1.6, gold, 1) + star(0, 20, 5)
        + vine(24, -10, 8, 1.05) + vine(-28, -8, 5, 0.88), 0, scale);
}

function balLantern(x, y, scale, drift = 0) {
    const ribs = repeat(6, i => line(`M-18 ${-15 + 6 * i}Q0 ${-10 + 6 * i} 18 ${-15 + 6 * i}`, "#a55751", 1));
    return place(x, y, (drift ? "" : line("M0 -26V-168", ink, 2)) + dot(0, 1, 57, "glowAmber")
        + path("M-13 -24Q-28 0 -12 24H12Q28 0 13 -24Z", "shade", ink, 2)
        + fade(0.55, ribs) + star(0, 1, 11, "#fff5c8")
        + box(-13, -27, 26, 6, ink, 2) + box(-12, 21, 24, 6, ink, 2)
        + line("M-8 -25H7M-8 23H7", gold, 1.4)
        + (drift ? light(0, 28, 2) : path("M0 23L-4 41L0 39L4 41Z", "#bf5450", ink)
            + dot(0, 30, 3, gold)), drift, scale);
}

function balcony() {
    const moon = place(305, 72, dot(0, 0, 80, "glowMoon") + dot(0, 0, 42, "glowMoon")
        + path("M11 -29A31 31 0 1 0 31 5A28 28 0 0 1 11 -29Z", "#fff3c5")
        + star(15, -11, 7) + star(1, -21, 3) + star(-46, 17, 4));
    const door = box(0, 0, 94, 270, ink) + box(0, 0, 86, 270, "#914c59")
        + box(0, 0, 66, 270, "cloth") + box(0, 0, 64, 157, "shade")
        + box(0, 65, 65, 7, "#743859") + box(66, 0, 5, 270, ink)
        + box(76, 103, 9, 31, ink, 4) + dot(80, 111, 5, gold)
        + line("M80 111H59", "#bb654c", 6) + line("M80 110H59", lemon, 2);
    const comet = path("M769 31L685 83L680 80Z", "#c09fe7") + star(682, 82, 6)
        + path("M799 46L744 83L742 81Z", "#a697d8") + star(744, 82, 3);
    return balCity(0, moon + comet) + door + houseplant(460, 234, 1.33)
        + flowers(618, 163, 0.6) + houseplant(885, 235, 1.12)
        + fairyLights(18, [[153, -4, 26], [421, -6, 25], [594, -5, 20], [834, 3, 25], [970, -8, 25]])
        + balBasket(143, 74, 0.95) + vine(192, -7, 8) + vine(409, -6, 11)
        + balLantern(541, 77, 0.9) + balBasket(853, 59, 0.8, "bowl") + vine(928, -7, 11);
}

function balcony2() {
    // Clothes sit on the tangent to the dipping washing line.
    const peg = box(-3, -6, 6, 16, ink, 2) + box(-2, -5, 4, 13, "#de8f66", 1) + dot(0, 1, 1.2, ink);
    const balPinned = (x, gap, art) => {
        const t = x / 500;
        const pegs = gap ? place(-gap, -1, peg, -9) + place(gap, -1, peg, 7) : peg;
        return place(x, 22 + 100 * t * (1 - t), art + pegs, Math.atan((1 - 2 * t) / 5) * 180 / Math.PI);
    };
    const towel = path("M-32 0H32Q22 41 42 83Q8 74 -26 88Q-43 55 -32 0Z", "cloth", ink, 2.3)
        + line("M-25 78Q6 67 36 73M-25 72Q6 61 35 67", "#e79c8b", 2)
        + repeat(3, i => star(-15 + i * 15, 32 + (i % 2) * 11, 6, "#dc978e"));
    const sock = path("M-9 0H10V30Q36 36 26 48Q22 55 -6 45Q-13 42 -9 26Z", "bowl", ink, 2)
        + path("M18 32Q12 37 16 49Q37 51 25 36M-10 29Q2 31 -5 45Q-14 44 -10 29", "#e99b70")
        + line("M-7 5H8M-7 11H8", "#f3c997", 2);
    const shirt = path("M-39 0Q-7 7 39 0L31 53L52 49L58 76L23 88Q4 73 -11 91L-42 85L-41 59L-29 57Z", "cushion", ink, 2.5)
        + path("M-28 5L-24 51L-14 18M31 6L22 42L21 23M-9 86Q3 72 19 84Q3 61 -9 86", "#9e425c")
        + line("M-34 6Q-6 11 35 6M-37 62V81M49 55L54 74", "#fdb98b", 2.3)
        + star(3, 45, 17, "#f5b979") + star(-11, 37, 5) + star(17, 53, 4);
    const laundry = line("M0 22Q250 72 500 22L614 -5", ink, 2.5)
        + balPinned(106, 25, towel) + balPinned(205, 0, place(0, 0, sock, -9))
        + balPinned(253, 0, place(0, 0, sock, -15)) + balPinned(363, 30, shirt);
    const plane = place(708, 71, path("M-45 -6L39 -16L-13 19L-20 3Z", "#f5c59f", ink, 1.8)
        + path("M-20 3L39 -16L-9 5L-13 19Z", "#b26883", ink, 1.3)
        + path("M-9 5L39 -16L4 21Z", "#fce1ac", ink, 1.8), -6);
    const loop = '<g stroke-dasharray="4 6">' + line("M477 96C508 62 620 132 608 82C595 38 529 99 591 103Q629 105 676 79", "#efbdc7", 1.4) + "</g>";
    return balCity(1, loop + plane) + laundry + houseplant(514, 237, 1.03)
        + flowers(818, 162, 0.8, "#d473a4") + flowers(874, 163, 0.61, "#ffb875")
        + balPost([[209, -3, 23], [477, -9, 21], [744, -6, 22], [972, -6, 26]])
        + vine(458, -6, 8) + balBasket(864, 59, 0.78) + vine(926, -4, 13);
}

function balCaps(x, y, scale) {
    function balCap(angle, size, tint) {
        const gills = repeat(11, i => {
            const dx = (i - 5) * 6;
            return line(`M${dx} -4Q${dx * 0.6} 0 ${dx / 4} 0`, "#b75c64", 0.85);
        });
        const spots = [[-21, -16, 4], [-7, -11, 3], [2, -26, 5], [19, -15, 3.7], [11, -11, 1.8]];
        return place(0, 0, path("M-12 6Q-5 -32 -6 -65H6Q2 -29 14 6Z", "stem", ink, 2.2)
            + path("M-9 -49L-3 -54L9 -48Q6 -44 1 -46Q-8 -41 -9 -49", "#e5907b", ink, 1.5)
            + place(0, -62, oval(0, -3, 36, 11, "#ffcf85") + gills
                + path("M-36 0C-38 -15 -16 -37 0 -37S38 -15 36 0Q33 6 26 1Q-1 -9 -27 1Q-34 6 -36 0Z", tint, ink, 2.4)
                + line("M-30 -12Q-23 -24 -9 -30", "#ffa986", 2)
                + spots.map(([x, y, r]) => dot(x, y, r, "#ffd6af")).join("")
                + oval(0, 3, 48, 22, "glowAmber") + line("M-25 4Q0 11 25 4", lemon, 1.3)), angle, size);
    }
    const trough = path("M-76 -2H76L65 49H-65Z", "#583352", ink, 3)
        + box(-80, -6, 160, 14, ink, 5) + box(-78, -4, 156, 8, "#ad5e59", 3)
        + box(-68, -3, 87, 1.7, "#db8366", 1) + line("M-67 17H67", "#7f4358", 2);
    return place(x, y, dot(0, -58, 84, "glowAmber") + balCap(-34, 0.9, "cloth")
        + balCap(4, 1.29, "cushion") + balCap(44, 0.79, "cloth") + balCap(-11, 0.58, "copper")
        + trough + vine(60, -14, 6) + vine(-59, -11, 8, 0.85), 0, scale);
}

function balcony3() {
    const spores = repeat(18, i => {
        const x = 76 + i * 283 % 760, y = 44 + i * 73 % 79;
        return dot(x, y, 8, "glowMoon") + star(x, y, 2 + i % 3, "#ffd494");
    });
    return balCity(2, spores) + houseplant(115, 220, 1.04) + balCaps(219, 166, 0.91)
        + balCaps(320, 170, 0.56) + flowers(433, 162, 0.88, "#e5808c")
        + houseplant(590, 233, 1.03) + balCaps(698, 176, 1.03) + houseplant(907, 232, 1.29)
        + balPost([[116, 3, 17], [354, -9, 23], [534, -6, 29], [801, -3, 20], [972, 3, 27]])
        + balBasket(79, 58, 0.73) + vine(124, -5, 7) + balBasket(384, 55, 0.71, "bowl")
        + vine(496, -3, 10) + vine(518, -5, 7) + balLantern(559, 70, 0.69)
        + balBasket(827, 77, 0.95) + vine(876, -5, 7);
}

function balWheel(x, y) {
    const rim = "#493965";
    const spokes = repeat(12, i => place(0, 0, line("M0 0L-16 -57L16 -57Z", rim, 1.15)
        + line("M0 0V-62", rim, 1.7), i * 30));
    const seats = repeat(12, i => {
        const a = i * Math.PI / 6;
        return place(Math.cos(a) * 62, Math.sin(a) * 62,
            line("M0 0V6", rim, 1.8) + box(-6, 5, 12, 13, rim, 4)
            + box(-4, 7, 8, 5, i % 3 ? "#ffc48e" : "#95cad2", 1.5)
            + line("M0 7V12M-6 6H6", rim, 1.3) + light(0, 0, 1.7));
    });
    return place(x, y, dot(0, 0, 82, "glowMoon") + path("M-44 71L0 -9L44 71H33L0 3L-33 71Z", rim)
        + line("M-39 69L0 -4L39 69", "#c97b86", 1.6) + spokes
        + path("M-62 0A62 62 0 1 0 62 0A62 62 0 1 0 -62 0", "none", rim, 4)
        + path("M-54 0A54 54 0 1 0 54 0A54 54 0 1 0 -54 0", "none", "#efa189", 1.2)
        + seats + dot(0, 0, 12, rim) + dot(0, 0, 10, "#c76e79") + star(0, 0, 9));
}

function balRoost(x, y) {
    const bird = path("M-12 -6Q-21 -14 -26 -10L-14 1Q-3 14 12 6Q20 1 15 -9C19 -25 -4 -25 -4 -11Z", "#305670", ink, 1.8)
        + path("M-2 -4Q0 -12 15 -9Q20 8 4 8Z", "#eb845c")
        + path("M-18 -7Q-6 7 4 -4Q-1 -12 -18 -7", "#599699", ink, 1.2)
        + path("M15 -13L23 -10L15 -8Z", gold, ink) + dot(9, -14, 2.4, ink) + dot(9, -14.5, 0.8, lemon);
    return place(x, y, line("M0 -125V-17", ink, 3) + line("M-1 -100V-20", gold, 0.9)
        + path("M-34 63V9L0 -23L34 9V63Z", "copper", ink, 2.4)
        + line("M-23 14V61M-9 8V61M9 8V61M23 14V61", "#a45351", 1.6)
        + dot(0, 23, 18, "#efa264") + dot(0, 23, 15, ink) + star(0, 22, 6, "#eeb577")
        + path("M-46 11L0 -30L46 11L40 20L0 -15L-40 20Z", "bowl", ink, 2.7)
        + line("M-40 10L0 -25L39 10", "#9bc396", 1.8)
        + box(-43, 59, 105, 9, ink, 3) + box(-40, 60, 100, 4, "#cf8064", 2)
        + place(48, 51, mirror(bird)) + vine(-32, 49, 6, 0.66));
}

function balcony4() {
    return balCity(3, "", balWheel(299, 103)) + houseplant(84, 231, 1.22)
        + flowers(440, 163, 0.72, "#f0aa67") + houseplant(810, 219, 0.91)
        + balPost([[132, -5, 27], [347, -9, 18], [536, -6, 26], [703, -7, 19], [970, -5, 30]])
        + balLantern(131, 69, 0.78) + vine(165, -6, 9) + balBasket(551, 74, 0.9)
        + balRoost(703, 73) + vine(735, -5, 5) + balBasket(899, 51, 0.64, "bowl");
}

function balcony5() {
    const dawn = place(415, 98, dot(0, 0, 131, "glowAmber") + dot(0, 0, 81, "glowMoon")
        + dot(0, 0, 36, "#ffd392") + dot(0, 0, 33, "#ffebba")
        + path("M-77 2Q-57 -5 -31 -1L-12 2ZM-13 13Q14 7 46 9L73 13Z", "#f7b695")
        + line("M-54 6H-30M-17 16H42M49 16H71", "#ffdbac", 1.2));
    const birds = [[457, 68, 0.8], [478, 54, 1], [503, 59, 0.69], [517, 44, 0.56], [539, 50, 0.48]]
        .map(([x, y, size]) => place(x, y, path("M-12 -6Q-4 -6 0 0Q6 -5 13 -3Q4 -1 0 5Q-4 -3 -12 -6", "#393154"), -10, size)).join("");
    const wishes = balLantern(143, 75, 0.49, 6) + balLantern(209, 41, 0.25, -8)
        + balLantern(325, 71, 0.31, 9) + balLantern(579, 70, 0.34, -9)
        + balLantern(699, 48, 0.23, 12) + balLantern(834, 82, 0.51, 9);
    return balCity(4, dawn + birds + wishes)
        + houseplant(130, 227, 1.13) + flowers(225, 162, 0.59, "#ffae70")
        + houseplant(817, 233, 1.15) + flowers(914, 164, 0.91)
        + balPost([[140, -3, 22], [272, 1, 15], [604, -4, 26], [804, -6, 21], [970, 3, 26]])
        + balBasket(68, 64, 0.81, "bowl") + balLantern(273, 85, 0.81)
        + vine(248, -6, 6) + vine(750, -2, 9) + balBasket(890, 57, 0.72);
}

const gradients = [
    ramp("bowl", "#8fc1ae", "#498599", "#23566a"),
    ramp("horn", "#e56f51", "#ae4a4b", "#873349"),
    ramp("tank", "#64dccc", "#366e98", "#383464"),
    ramp("fire", "#ff895a", "#ffc867", "#ffe385"),
    ramp("mirrorGlass", "#334374", "#9476ae", "#c58898"),
    ramp("wall", "#211b40", "#674267", "#413355", "#2f2444"),
    ramp("loungeWall", "#392140", "#894858", "#542a46", "#352549"),
    ramp("dusk", "#422c72", "#b35a97", "#ffae87", "#6e5594"),
    ramp("dawn", "#144876", "#31879b", "#f3b685", "#b66578"),
    ramp("copper", "#e88b5c", "#bc5447", "#8a3d50"),
    ramp("fridge", "#5da9a3", "#246174"),
    ramp("tileShade", "#121935/0.76", "#192d43/0.13", "#16213a/0.21"),
    ramp("shade", "#d55749", "#ffc061", "#fff4a7"),
    ramp("screen", "#62d6bd", "#79bbad", "#4e7e8b"),
    ramp("sofa", "#417e83", "#26596c", "#1b3954"),
    ramp("cushion", "#e68a67", "#b74259"),
    ramp("glowTV", "#8affc0/0.2", "#70ffd6/0.11", "#56ffc2/0"),
    ramp("floorShade", "#191530/0", "#191530/0.38", "#11142d/0.86"),
    ramp("sky", "#182466", "#5954b3", "#db86bf", "#5654a6"),
    ramp("leaf", "#4b9391", "#205264"),
    ramp("cap", "#ff684e", "#ea4651", "#ff8848"),
    ramp("stem", "#ffac58", "#ffe59d", "#de6c57"),
    ramp("cloth", "#422858", "#a05579", "#533366"),
    ramp("pillow", "#e89999", "#a3678d"),
    ramp("duvet", "#554e98", "#34224c"),
    ramp("glowAmber", "#ffa248/0.85", "#ff8149/0.34", "#fa7651/0.12", "#f9514a/0"),
    ramp("glowMoon", "#ffeaa5/0.76", "#ffcfbb/0.17", "#f5c6cd/0"),
    ramp("glowBlue", "#638cff/0.91", "#7b8bff/0.52", "#8d89ff/0"),
].join("");

export function room(name,[width,height]) {
    const draw = {
        bedroom, lounge, kitchen, bathroom, balcony,
        "bathroom-2": bathroom2,
        "bathroom-3": bathroom3,
        "bathroom-4": bathroom4,
        "bathroom-5": bathroom5,
        "balcony-2": balcony2,
        "balcony-3": balcony3,
        "balcony-4": balcony4,
        "balcony-5": balcony5,
        "bedroom-2": wardrobe,
        "bedroom-3": vanity,
        "bedroom-4": observatory,
        "bedroom-5": study,
        "lounge-2": listeningRoom,
        "lounge-3": greenhouse,
        "lounge-4": playroom,
        "lounge-5": fireplace,
        "kitchen-2": pantry,
        "kitchen-3": breakfast,
        "kitchen-4": bakehouse,
        "kitchen-5": conservatory,
    }[name];
    if (!draw) return dreamRoom(name, [width,height]);
    return `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 960 270"
        stroke-linejoin="round" stroke-linecap="round">
        <defs>${gradients}</defs>
        ${draw()}${box(0, 140, 960, 130, "floorShade")}
    </svg>`;
}
