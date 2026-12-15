// Lucid Dream. Draw in room units, y down. Each pair of landmarks makes a
// 960-unit spread. A 480-unit camera can be on either side of the fold.
const ink = "#181435", plum = "#392053", sun = "#ffb86c", cream = "#ffedb1";
const mint = "#87f3da", pink = "#ff809f", lilac = "#ba9cfb";
const many = (n, paint) => Array.from({length:n}, (_, i) => paint(i)).join("");
const fill = c => c === "none" || c.startsWith("#") ? c : `url(#${c})`;
const path = (d, c, stroke = "none", w = 1) =>
    `<path d="${d}" fill="${fill(c)}" stroke="${stroke}" stroke-width="${w}"/>`;
const line = (d, c, w = 1) => path(d, "none", c, w);
const oval = (x, y, a, b, c, stroke = "none", w = 1) =>
    `<ellipse cx="${x}" cy="${y}" rx="${a}" ry="${b}" fill="${fill(c)}" stroke="${stroke}" stroke-width="${w}"/>`;
const dot = (x, y, r, ...paint) => oval(x, y, r, r, ...paint);
const box = (x, y, w, h, c, r = 0) =>
    `<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="${fill(c)}" rx="${r}"/>`;
const put = (x, y, art, scale = 1, angle = 0) =>
    `<g transform="translate(${x} ${y}) rotate(${angle}) scale(${scale})">${art}</g>`;
const mirror = art => `<g transform="scale(-1 1)">${art}</g>`;
const fade = (alpha, art) => `<g opacity="${alpha}">${art}</g>`;
const wheel = (n, art) => many(n, i => put(0, 0, art, 1, 360 * i / n));

function ramp(id, ...stops) {
    const radial = id.startsWith("light");
    const tag = radial ? "radialGradient" : "linearGradient";
    return `<${tag} id="${id}" ${radial ? "" : 'x2="0" y2="1"'}>` + stops.map((stop, i) => {
        const [color, alpha = 1] = stop.split("/");
        return `<stop offset="${i / (stops.length - 1)}" stop-color="${color}" stop-opacity="${alpha}"/>`;
    }).join("") + `</${tag}>`;
}

const dyes = [
    ramp("brass", "#ffe190", "#e58d4f", "#873762"),
    ramp("coral", "#ffb379", "#e34b76", "#702359"),
    ramp("jade", "#7deed2", "#2896a0", "#27416f"),
    ramp("iris", "#ec97df", "#7c59b5", "#312058"),
    ramp("midnight", "#302450", "#131333", "#33245c"),
    ramp("pearl", "#ecdcca", "#9ba1d2", "#4b518c"),
    ramp("candy", "#fee796", "#fb7660", "#cf3469"),
    ramp("sea", "#202568", "#3875a3", "#78dec4"),
    ramp("veil", "#151334/0", "#171135/0.22", "#171432/0.64", "#100e29/0.97"),
    ramp("lightHoney", "#ffb549/0.75", "#ff6b47/0.32", "#fa4b68/0"),
    ramp("lightIce", "#71ffde/0.71", "#41c4f3/0.32", "#0659ff/0"),
    ramp("lightRose", "#ff9cd7/0.67", "#ed549f/0.28", "#e331b2/0"),
].join("");

function spark(x, y, size, color = cream) {
    return put(x, y, path("M0 -9Q1 -1 6 0Q1 1 0 9Q-1 1 -6 0Q-1 -1 0 -9", color), size / 9);
}

function rosette(x, y, scale, tint = sun) {
    const petal = path("M0 -1Q-8 -12 0 -22Q8 -12 0 -1", tint, ink, 0.9)
        + path("M0 -17Q-3 -9 0 -6Q3 -9 0 -17", plum);
    return put(x, y, wheel(8, petal) + dot(0, 0, 6, ink) + spark(0, 0, 5), scale);
}

function orbitRing(x, y, art, scale, angle, color) {
    const ring = "M-87 0A87 14 0 0 1 87 0";
    const front = "M-87 0A87 14 0 0 0 87 0";
    return put(x, y, line(ring, color, 1.6) + art + line(front, ink, 5)
        + line(front, color, 2) + spark(-70, 8, 4) + dot(78, 5, 4.2, "coral", ink, 1.1), scale, angle);
}

function crescent(x, y, scale, angle = 0) {
    return put(x, y, dot(0, 0, 66, "lightHoney")
        + path("M8 -32A33 33 0 1 0 30 16Q-17 21 8 -32Z", "brass", ink, 2)
        + line("M-28 -7Q-24 -22 -8 -27", cream, 2.4) + spark(13, -7, 9)
        + spark(28, -20, 4, pink) + dot(19, 4, 1.6, cream), scale, angle);
}

function garland(x, y, scale, tilt, tint) {
    const vine = line("M0 -100V-6C0 14 -16 46 2 86", ink, 3)
        + many(6, i => put(i > 0 && i < 5 ? -5 : -1, i * 15,
            path("M0 0Q7 -13 23 -4Q18 17 0 0", "jade", ink, 1.8)
            + line("M1 0L15 -3", "#7bd2b9", 1.4), 1 - i * 0.071, i % 2 ? 149 : 30))
        + rosette(2, 89, 0.67, tint);
    return put(x, y, vine, scale, tilt);
}

// Stars and broad, looping washes always meet at the same height. The edge
// ornament straddles two panels, leaving the entire middle open for scenery.
function heavens(n, accent) {
    const stream = "M-1 78C126 -37 238 6 388 81S627 207 745 75Q871 -60 961 78";
    const sky = box(0, 0, 960, 270, "sky")
        + fade(0.12, line(stream, accent, 22) + line("M-1 97C126 -18 245 18 385 94S633 216 757 89Q874 -36 961 97", mint, 5));
    const stars = many(60, i => {
        const x = (i * 137.7 + n * 31) % 954 + 3, y = (i * i * 5.1 + i * 27.1 + 18 * n) % 145;
        return i % 6 ? dot(x, y, 0.6 + i % 3 * 0.24, i % 2 ? mint : lilac) : spark(x, y, 2 + i % 5);
    });
    return sky + fade(0.74, stars);
}

function border(accent) {
    const edge = path("M0 0H57Q7 16 8 89Q5 179 36 251L0 263Z", ink)
        + line("M36 0Q3 16 5 74M5 93Q1 145 15 188", accent, 1.5);
    return edge + put(960, 0, mirror(edge)) + rosette(0, 83, 0.88, accent) + rosette(960, 83, 0.88, accent);
}

// Clockwork Bedroom. Brass hanging from silk, and clocks giving way to sleep.
function gear(x, y, size, angle, color = "brass") {
    const tooth = path("M-7 -32L-5 -43H5L7 -32", color, ink, 2.2);
    return put(x, y, wheel(12, tooth) + dot(0, 0, 34, color, ink, 2.2)
        + dot(0, 0, 27, plum, ink, 2) + wheel(6, box(-2.4, -28, 4.8, 25, "#bd6e65", 2))
        + dot(0, 0, 10, "brass", ink, 2) + dot(0, 0, 4, ink)
        + line("M-29 -9Q-24 -26 -9 -29", cream, 1.7), size, angle);
}

function clockFace(hand) {
    const dial = dot(0, 0, 51, ink) + dot(0, 0, 48, "brass")
        + dot(0, 0, 43, "midnight", "#85325a", 1.8)
        + wheel(12, path("M0 -41L2.4 -37L0 -32L-2.4 -37Z", sun))
        + wheel(4, dot(0, -36, 2.2, cream)) + dot(0, 0, 29, "none", "#794d88", 1.3);
    const needle = path("M0 8L-2 -22L0 -31L2 -22Z", cream);
    return dial + put(0, 0, needle, 0.78, hand) + put(0, 0, needle, 1, hand * 2 + 90)
        + dot(0, 0, 5, "coral", ink, 1) + dot(-1, -1, 1.8, cream);
}

function meltingClock(x, y, scale, angle, hand) {
    const shape = "M-66 -4C-62 -87 49 -79 66 -21C83 42 23 15 35 83Q35 106 22 103C-2 97 28 32 -14 55C-51 75 -41 4 -59 55Q-65 77 -72 66C-83 54 -64 32 -66 -4Z";
    const face = "M-54 -4C-48 -71 42 -67 56 -17C69 33 17 13 27 74C18 79 35 15 -13 42C-43 54 -37 -5 -55 27Z";
    const bell = path("M-58 -43C-79 -58 -47 -90 -29 -66Z", "coral", ink, 3)
        + line("M-60 -59Q-55 -69 -44 -69", sun, 2) + line("M-48 -50L-41 -43", ink, 7);
    const drips = line("M-67 57Q-55 0 -60 -4Q-58 -44 -26 -54M-31 31Q-27 55 -14 49M28 92Q21 76 26 49", cream, 2.6)
        + oval(-67, 80, 3.8, 6.4, "brass") + dot(30, 117, 5.5, "brass");
    const marks = many(12, i => {
        const a = i * Math.PI / 6;
        const extra = [0,0,0,0,0,11,-3,2,-4,0,0,0][i];
        return put(46 * Math.sin(a), -39 * Math.cos(a) - 5 + extra,
            path("M0 -5L2.8 0L0 5L-2.8 0Z", i % 3 ? sun : mint), 1, i * 30);
    });
    return put(x, y, oval(0, -8, 108, 96, "lightRose") + bell + mirror(bell)
        + path(shape, "brass", ink, 3.25) + path(face, "midnight", "#8c3757", 2.1)
        + drips + marks + rosette(0, -4, 1.15, "#945392")
        + put(0, -4, line("M0 6V-35", mint, 3.7) + path("M-5 -27L0 -37L5 -27Z", mint), 1, hand)
        + line("M0 -4Q-23 -8 -30 -19", sun, 4) + dot(0, -4, 5, "brass", ink, 1.6)
        + spark(-43, -41, 8) + spark(56, -23, 5), scale, angle);
}

function bed(x, y, scale, angle = 0) {
    const pillow = path("M-50 -18Q-51 -30 -36 -22Q-3 -34 37 -21Q57 -30 46 -12Q52 1 41 15Q47 24 32 20Q-6 27 -34 20Q-54 29 -47 10Q-54 2 -50 -18Z", "iris", ink, 2.8)
        + line("M-42 -17Q-1 -25 39 -15M-42 15L-33 11M37 15L32 9", pink, 1.7) + spark(0, -7, 6);
    return put(x, y, path("M-119 -67Q-72 -103 -43 -48L-15 8H112V49H-119Z", "#56264e", ink, 4)
        + line("M-112 -61Q-77 -87 -51 -44", "#be6078", 4)
        + box(-131, -67, 12, 152, ink, 5) + dot(-125, -70, 12, "brass", ink, 3)
        + put(-70, -19, pillow, 1, 19) + put(-35, -5, pillow, 0.83, -8)
        + box(-122, 1, 254, 76, "#3a2b69", 23)
        + path("M-5 -5Q44 -26 106 -7Q143 -4 137 69Q116 87 98 72Q45 84 26 64Q28 13 -5 -5Z", "jade", ink, 3)
        + path("M-30 -4Q27 -28 84 -16Q49 1 61 29L17 36Q14 8 -30 -4", "#717bc7", ink, 2)
        + line("M28 27L53 23M74 56Q112 64 126 52", lilac, 2.8)
        + rosette(95, 21, 0.88, "#76c2c5"), scale, angle);
}

function hourglass(x, y, size, tilt) {
    const bowl = path("M-38 -56C-39 -21 -6 -18 -5 0H5C6 -18 39 -21 38 -56Z", "#4b5595", ink, 2.6)
        + line("M-32 -47Q-30 -30 -14 -20", "#accaea", 3)
        + box(-51, -64, 102, 11, "brass", 4) + box(-44, -69, 88, 5, ink, 2);
    return put(x, y, dot(0, 4, 90, "lightHoney") + box(-48, -54, 6, 108, "#be6a68", 2)
        + box(42, -54, 6, 108, "#be6a68", 2) + bowl + put(0, 0, bowl, 1, 180)
        + path("M-26 -34Q0 -27 26 -34Q4 -13 2 -2H-2Q-6 -15 -26 -34M-32 53L0 29L32 53Z", "candy")
        + line("M0 -2V30", sun, 1.8) + spark(4, 17, 5) + spark(-9, 4, 3), size, tilt);
}

function cuckoo(x, y, size) {
    const weight = line("M0 15V95", sun, 2) + rosette(0, 89, 0.86, sun);
    const bird = path("M-14 -33C-13 -50 2 -47 3 -37L17 -44Q13 -23 -9 -25Z", "jade", ink, 2)
        + path("M-13 -37L-23 -33L-12 -31", sun) + dot(-8, -38, 2, ink);
    return put(x, y, put(0, 0, weight, 1, 21)
        + path("M-50 -27L0 -79L50 -27V37L0 69L-50 37Z", "#883d59", ink, 4)
        + path("M-67 -25L0 -92L67 -25L57 -16L0 -72L-57 -16Z", "brass", ink, 3)
        + path("M-18 -26V-41A18 18 0 0 1 18 -41V-26Z", ink) + bird
        + put(0, 14, clockFace(32), 0.75) + dot(0, 58, 4, sun), size);
}

function pendulum(x, y, size, angle) {
    return put(x, y, line("M0 -200V-22", ink, 5) + line("M-1 -200V-22", sun, 1.4)
        + gear(0, 0, 1, angle, "iris") + put(0, 0, clockFace(105), 0.6), size, angle);
}

function clockwork(n) {
    const far = fade(0.22, many(7, i => gear(68 + i * 137, 153 + 43 * Math.sin(i + n), 1.7 + i % 2, i * 21, "iris")));
    const spreads = [
        () => gear(106, 105, 1.29, -15, "jade") + crescent(416, 60, 0.71)
            + bed(446, 169, 1.09) + meltingClock(253, 98, 1.11, -8, 34)
            + pendulum(605, 57, 0.91, 9) + hourglass(770, 106, 1.19, 16) + gear(880, 141, 0.85, 4),
        () => bed(189, 127, 1.04, -17) + gear(132, 184, 0.95, 0)
            + pendulum(343, 73, 1.23, -22) + pendulum(442, 101, 0.91, 12)
            + crescent(568, 80, 1.19, 17) + bed(819, 168, 0.93) + cuckoo(743, 94, 0.98),
        () => gear(68, 130, 0.84, 45) + hourglass(192, 86, 1.21, -24)
            + gear(356, 81, 1.48, 0, "jade") + gear(452, 131, 1.12, 4)
            + bed(725, 166, 1.38, 4) + meltingClock(675, 89, 0.96, 11, 148) + crescent(889, 62, 0.79),
        () => pendulum(77, 64, 0.74, 6) + cuckoo(250, 115, 1.22)
            + gear(438, 84, 1.21, 25) + gear(505, 124, 0.6, 5, "jade")
            + bed(650, 130, 0.78, 16) + pendulum(807, 71, 1.29, -17) + pendulum(892, 121, 0.72, 18),
        () => hourglass(108, 108, 0.87, 21) + gear(338, 106, 2.56, 12, "jade")
            + put(338, 106, clockFace(312), 1.43) + crescent(536, 64, 0.85, -22)
            + bed(636, 172, 1.27) + meltingClock(791, 86, 0.92, 8, 65) + pendulum(901, 45, 0.71, 12),
    ];
    const curtain = many(4, i => put(240 * i, 0,
        path("M0 -4Q113 43 240 -4V-21H0Z", "#462051")
        + line("M0 -4Q113 43 240 -4", "#aa5783", 1.8)
        + line("M120 20V32", sun) + spark(120, 33, 4, sun)));
    return far + curtain + spreads[n]();
}

// Vinyl Lounge. All the grooves, cones and tape reels rhyme with the planets.
function record(tint, turn = 0) {
    const glint = path("M-47 -19Q-41 -35 -31 -41L-10 -14L-16 -7ZM-26 -44L-21 -46L-7 -16L-8 -16Z", "#66559a");
    return put(0, 0, dot(0, 0, 54, "midnight", ink, 3.4) + dot(0, 0, 51, "none", "#8162a0", 1.1)
        + glint + put(0, 0, glint, 1, 180)
        + many(5, i => dot(0, 0, 22 + 6 * i, "none", i % 2 ? "#3e3371" : "#352555", 1.25))
        + dot(0, 0, 19, tint, ink, 2) + dot(0, 0, 14, "none", cream, 0.9)
        + dot(0, 0, 4, ink) + line("M-8 -6Q-2 -12 7 -7", cream, 2), 1, turn);
}

function recordMoon(x, y, size, tilt, color = "coral") {
    return orbitRing(x, y, dot(0, 0, 92, "lightRose") + record(color, -18), size, tilt, mint);
}

function speaker(x, y, scale, angle) {
    const cone = dot(0, 0, 31, ink) + dot(0, 0, 28, "#633559", "#f08c73", 2)
        + dot(0, 0, 24, "midnight", ink, 1.5) + dot(0, 0, 13, ink)
        + dot(0, 0, 10, "iris") + line("M-21 -4Q-20 -16 -9 -19", lilac, 2.4);
    return put(x, y, box(-44, -70, 88, 147, ink, 10) + box(-41, -67, 82, 140, "coral", 8)
        + box(-36, -61, 72, 128, "#2a2150", 5) + put(0, -31, cone, 0.77) + put(0, 26, cone)
        + box(-15, 60, 30, 3, sun, 1)
        + many(3, i => line(`M${48+i*6} 10q12 13 0 28`, i === 1 ? pink : sun, 2)), scale, angle);
}

function tape(x, y, scale, angle) {
    const reel = dot(0, 0, 13, ink) + wheel(6, box(-2, -11, 4, 6, cream, 1)) + dot(0, 0, 5, "#7a5283");
    return put(x, y, box(-68, -43, 136, 86, ink, 7) + box(-65, -40, 130, 80, "iris", 5)
        + box(-59, -35, 118, 56, "#ffc390", 5) + box(-59, -21, 118, 32, "#ee656b")
        + box(-48, -19, 96, 33, ink, 17) + box(-44, -16, 88, 27, "#613069", 14)
        + put(-28, -3, reel) + put(28, -3, reel)
        + path("M-44 40L-39 25H39L44 40Z", "#4f2a6a", ink, 2)
        + dot(-29, 33, 3, ink) + dot(29, 33, 3, ink) + line("M-50 -28H19M29 -28H46", "#be5f66", 2.4), scale, angle);
}

function couch(x, y, size, angle) {
    const wing = path("M0 24H-132Q-169 8 -149 -30Q-136 -49 -106 -22Q-129 -110 -65 -102Q-31 -103 0 -83", "jade", ink, 3)
        + line("M-137 -30Q-121 -42 -103 -9M-103 -31Q-119 -92 -68 -96", "#8fdfba", 3.5)
        + dot(-71, -56, 6, "#143350") + dot(-71, -57, 3.5, "#64b9ab");
    const cushion = path("M-27 -25Q0 -31 28 -26Q35 -2 26 25Q-6 31 -27 23Q-34 0 -27 -25", "coral", ink, 2)
        + rosette(0, -2, 0.84, sun);
    return put(x, y, wing + mirror(wing)
        + box(-105, -25, 210, 44, "#224064", 18) + box(-103, -24, 206, 33, "jade", 16)
        + put(-66, -48, cushion, 1, -16) + put(63, -46, cushion, 0.92, 15), size, angle);
}

function fronds(x, y, size, tilt = 0) {
    const leaf = path("M0 -12Q-30 -51 -13 -77Q-2 -99 6 -112Q32 -72 9 -58L18 -62Q13 -45 0 -12Z", "jade", ink, 1.7)
        + line("M0 -11Q5 -47 4 -95M5 -59L-9 -72M4 -70L11 -80", "#93d6b4", 1.3);
    return put(x, y, many(7, i => put(0, -7, leaf, [0.71,0.92,1.1,1.01,0.95,0.8,0.64][i], (i-3)*19))
        + path("M-30 -28H30Q22 15 0 15Q-23 14 -30 -28Z", "coral", ink, 2)
        + box(-33, -33, 66, 10, "brass", 4) + spark(0, -9, 8), size, tilt);
}

function hiFi(x, y, size) {
    const dial = dot(0, 0, 12, ink) + dot(0, 0, 9, "pearl") + line("M0 -3L4 -7", plum, 2);
    return put(x, y, box(-100, -16, 200, 98, ink, 10) + box(-97, -12, 194, 56, "#ac5865", 7)
        + box(-92, -8, 184, 42, "#33214b", 5) + box(-45, 0, 90, 22, ink, 2)
        + many(17, i => box(-41 + 5 * i, 4 + (i*i % 13), 3, 16 - (i*i % 13), i > 12 ? pink : mint, 1))
        + put(-70, 11, dial) + put(70, 11, dial, 1, -60)
        + box(-95, 49, 190, 30, "#65345a", 5) + many(9, i => box(-69 + i * 16, 55, 11, 14, i % 3 ? "#352444" : "#a0526d", 1))
        + oval(-17, -15, 67, 10, ink) + oval(-17, -18, 65, 7, "#51456f") + oval(-17, -18, 21, 4, "#df725e")
        + line("M78 -13V-33L18 -11", ink, 8) + line("M78 -13V-33L18 -11", sun, 4)
        + box(11, -16, 16, 10, "#e05765", 2), size);
}

function horn(x, y, size, angle) {
    return put(x, y, path("M-25 80C-86 38 -33 14 -29 -22L47 -19C7 26 -65 24 -14 77Z", "brass", ink, 3)
        + line("M-37 55Q-57 20 -11 -6", sun, 4)
        + path("M-48 -33Q-55 -54 -31 -55Q-23 -83 1 -63Q26 -79 32 -54Q59 -51 47 -29Q61 -11 38 -5Q30 18 10 5Q-7 23 -22 3Q-46 10 -41 -10Q-63 -15 -48 -33Z", "candy", ink, 3)
        + oval(0, -26, 37, 26, "coral", cream, 1.7)
        + oval(0, -25, 18, 14, plum) + spark(0, -25, 10), size, angle);
}

function headphones(x, y, size) {
    const pad = box(-74, -12, 26, 52, ink, 12) + box(-71, -9, 20, 46, "coral", 10)
        + box(-60, -7, 12, 42, "#ffad6d", 5);
    const band = "M-62 0C-72 -109 72 -109 62 0";
    return put(x, y, record("jade") + line(band, ink, 16) + line(band, "#ed6579", 10)
        + line("M-61 -24Q-46 -89 19 -81", sun, 3) + pad + mirror(pad), size);
}

function vinyl(n) {
    const wave = "M-5 110C120 -51 190 196 330 99S490 7 620 93S776 203 965 110";
    const score = fade(0.37, many(4, i => put(0, i * 6 - 12, line(wave, i % 2 ? pink : lilac, 1.25))))
        + many(10, i => put(50 + 96 * i, 66 + 24 * Math.sin(i * 2 + n),
            oval(-4, 4, 5, 3, sun) + line("M0 4V-13L6 -8", sun, 2.2), 0.68 + i % 2 * 0.27, -18 + i * 6));
    const spreads = [
        () => speaker(94, 114, 0.93, -9) + recordMoon(257, 86, 1.13, -17)
            + hiFi(272, 162, 0.99) + fronds(440, 187, 1.1) + tape(576, 70, 0.84, 16)
            + couch(748, 186, 1, -7) + recordMoon(814, 59, 0.66, 14, "jade"),
        () => recordMoon(103, 83, 0.65, 26, "iris") + horn(237, 88, 1.17, 21)
            + hiFi(211, 169, 1.16) + speaker(388, 116, 1, 11)
            + fronds(550, 177, 0.98) + headphones(693, 114, 1.14) + speaker(863, 97, 0.94, -19),
        () => fronds(91, 168, 0.92) + couch(265, 178, 1.07, 6) + headphones(281, 79, 0.83)
            + recordMoon(487, 93, 0.97, 23, "jade") + horn(664, 93, 0.86, -15)
            + hiFi(693, 156, 0.95) + fronds(872, 152, 1.04, 14),
        () => line("M73 87C149 -87 216 194 325 53S409 123 462 113Q514 109 529 60", ink, 5)
            + tape(140, 89, 0.96, -23) + tape(333, 116, 1.14, 12)
            + speaker(512, 127, 1.12, -18) + recordMoon(668, 90, 1.2, -28, "iris")
            + speaker(856, 126, 1.2, 15),
        () => couch(181, 161, 0.76, -15) + recordMoon(222, 61, 0.73, 19)
            + speaker(356, 129, 1.07, -7) + speaker(688, 135, 1.12, 9)
            + headphones(516, 91, 1.01) + hiFi(517, 147, 1.24) + fronds(850, 182, 1.36),
    ];
    const equaliser = many(48, i => {
        const y = 159 + Math.sin(i * 0.74 + n) * 18 + Math.cos(i * 2.48) * 13;
        return box(i * 20 + 3, y, 14, 98, "#4e234e", 3) + box(i * 20 + 3, y - 5, 14, 3, pink, 1);
    });
    return fade(0.43, equaliser) + score + spreads[n]();
}

// Kettle Kitchen. The spouts point left. The tea, clouds and steam all
// curl in the opposite direction to the floating breakfast islands.
function steam(x, y, size) {
    const curl = "M0 0C-26 -36 38 -24 12 -56C54 -38 -1 -22 0 0M-8 -29C-6 -57 -49 -37 -29 -67C-43 -47 -1 -67 -8 -29";
    return put(x, y, fade(0.57, path(curl, "pearl")) + spark(-14, -58, 6) + spark(21, -25, 4), size);
}

function pot(x, y, scale, tilt, enamel = "coral") {
    const handle = "M37 -15C113 -66 85 38 35 30";
    const spout = "M-43 -2C-72 3 -63 -45 -94 -42L-119 -39C-84 -35 -105 26 -44 35Z";
    const body = "M-36 -38C-86 -21 -70 48 -32 51Q2 60 33 51C80 36 77 -24 35 -38Z";
    return put(x, y, steam(-106, -44, 0.97)
        + line(handle, ink, 19) + line(handle, "#c66557", 13) + line(handle, sun, 4.5)
        + path(spout, enamel, ink, 3) + line("M-103 -35C-81 -26 -98 7 -58 21", sun, 3)
        + oval(-106, -41, 15, 4, plum, "#fac779", 2)
        + path(body, enamel, ink, 3.5) + path("M-54 -12Q-54 -29 -28 -30Q-53 -10 -42 19Q-54 9 -54 -12Z", "#ffd89c")
        + line("M-59 19Q0 44 62 19M-53 -15Q0 1 55 -15", "#ffba7d", 2)
        + rosette(3, 10, 1.05, "#ffe6a1") + oval(1, -39, 45, 9, "brass", ink, 2)
        + path("M-36 -41Q-24 -66 0 -57Q26 -65 36 -41Z", enamel, ink, 2)
        + dot(0, -60, 10, "brass", ink, 2) + dot(-3, -64, 3, cream)
        + line("M-35 51Q-6 57 35 51", ink, 8) + line("M-34 51Q-6 57 34 51", sun, 3), scale, tilt);
}

function cup(x, y, scale, tilt, tint) {
    const handle = "M27 -25C67 -44 52 3 22 -6";
    return put(x, y, steam(-8, -38, 0.67) + oval(0, 6, 53, 9, "brass", ink, 2)
        + line(handle, ink, 11) + line(handle, sun, 6)
        + path("M-36 -31Q-35 7 -1 5Q33 8 36 -31Z", tint, ink, 2)
        + oval(0, -31, 36, 9, "#f9d098", ink, 2) + oval(0, -30, 31, 6, "#844257")
        + oval(-10, -31, 13, 2, "#ca7d68") + rosette(1, -12, 0.55, cream)
        + line("M-11 -31L-22 -24V-6", plum, 1.2) + box(-27, -8, 10, 12, "#d85462", 2), scale, tilt);
}

function berry(x, y, size, tilt) {
    const seeds = many(6, i => oval((i % 3 - 1) * 8, -5 + 9 * Math.floor(i / 3), 1.2, 2.1, cream));
    return put(x, y, path("M0 -15C21 -25 25 -3 1 19C-24 2 -21 -25 0 -15", "coral", ink, 2)
        + seeds + path("M0 -9Q-12 -7 -18 -18Q-6 -26 -1 -19L5 -26L4 -18Q13 -22 16 -16L4 -12L1 -5Z", "jade", ink, 1.2), size, tilt);
}

function citrus(x, y, size, tilt, tint) {
    const wedge = path("M-2 -5L-14 -33Q0 -39 14 -33L2 -5Z", tint)
        + line("M-6 -29L-4 -20", "#ffcea3", 2.2);
    return put(x, y, dot(0, 0, 44, "candy", ink, 2.8) + dot(0, 0, 38, "#fce4a3")
        + wheel(8, wedge) + dot(0, 0, 3, "#e99563"), size, tilt);
}

function pancake(x, y, size, tilt) {
    const flap = box(-66, -12, 132, 25, ink, 12) + box(-63, -10, 126, 19, "brass", 9)
        + oval(0, -6, 62, 11, "#f5b567") + line("M-55 0H-42M34 3H42", cream, 2);
    return put(x, y, many(4, i => put(i % 2 * 6, 40 - 15 * i, flap))
        + path("M-56 -12Q5 -29 64 -12Q67 -4 46 -3V19Q38 33 33 14V2Q9 -3 -6 2Q-19 4 -20 22V40Q-27 54 -33 42L-36 5Q-54 5 -56 -12Z", "#a84844", "#753249", 1.8)
        + line("M-48 -5Q-33 -6 -32 9L-29 32M39 -1V11", sun, 2.8)
        + berry(18, -28, 1, 21) + berry(-10, -24, 0.86, -18)
        + box(-35, -22, 22, 10, cream, 2) + oval(-26, 66, 3, 6, "brass"), size, tilt);
}

function cake(x, y, size, tilt) {
    const layer = path("M-64 -13V21Q0 42 64 21V-13Z", "coral", ink, 3)
        + path("M-63 2Q-10 15 63 2V11Q0 26 -63 11Z", "#ffcaa0")
        + path("M-65 -16C-63 -30 65 -33 65 -14V-2Q50 10 39 -5Q30 15 17 -3Q0 21 -17 -3Q-29 14 -37 -3Q-55 10 -65 -1Z", "pearl", ink, 2);
    return put(x, y, box(-5, 26, 10, 35, sun) + oval(0, 66, 31, 6, "brass", ink, 2)
        + oval(0, 27, 79, 11, "jade", ink, 2) + layer + put(0, -35, layer, 0.68)
        + berry(-18, -64, 0.96, -13) + berry(12, -65, 0.89, 20), size, tilt);
}

function spoon(x, y, size, angle) {
    return put(x, y, box(-5, -52, 10, 124, ink, 4) + box(-3, -50, 6, 119, "brass", 3)
        + oval(0, -49, 20, 32, "brass", ink, 3) + oval(0, -47, 14, 24, "#a84e56")
        + line("M-7 -31Q5 -24 11 -48", sun, 2.5) + spark(-11, -69, 6), size, angle);
}

function kettle(n) {
    const islandSky = many(9, i => put(105 * i + 48, 179 + 12 * Math.sin(2.5 * i + n),
        oval(0, 33, 97, 58, "#40335c") + dot(21, -3, 29, "#40335c")
        + dot(-24, 5, 39, "#40335c") + dot(3, -19, 24, "#40335c")));
    const stars = [[-65,-3],[-48,-1],[-26,19],[18,18],[39,-11],[47,2],[25,11],
        [39,-11],[22,-10],[0,-25],[-18,-11],[-39,-8],[-48,-1]];
    const drawing = line("M" + stars.map(p => p.join(" ")).join("L"), "#71d6ba", 1.4)
        + stars.map(([x,y], i) => i % 3 ? dot(x, y, 1.8, mint) : spark(x, y, 6)).join("");
    const spreads = [
        () => cup(71, 151, 0.84, -9, "iris") + pot(270, 105, 1.05, -13)
            + berry(383, 65, 0.74, 31) + pancake(474, 127, 0.95, -8)
            + put(613, 53, drawing) + spoon(623, 143, 0.65, 61) + cake(793, 113, 1.12, 11),
        () => spoon(109, 99, 1, 24) + orbitRing(260, 81, citrus(0, 0, 1.19, 0, "#f78b51"), 1.13, -13, sun)
            + berry(402, 120, 1.59, -14) + berry(446, 97, 0.91, 21)
            + cup(575, 133, 1.04, -16, "coral") + pot(789, 113, 0.97, 16, "jade"),
        () => cup(126, 144, 0.87, -21, "jade") + cake(296, 119, 1.15, 12)
            + put(470, 49, drawing, 0.85, -14) + citrus(504, 137, 0.79, -17, "#ed6562")
            + pancake(696, 128, 1.13, 8) + cup(721, 62, 0.66, -10, "iris") + spoon(887, 90, 0.91, 32),
        () => cup(138, 154, 0.96, -7, "iris") + pot(260, 79, 0.87, -29, "brass")
            + citrus(419, 118, 1, 18, "#f28356") + citrus(473, 143, 0.68, 9, "#c95578")
            + spoon(560, 88, 0.91, 14) + put(698, 54, drawing) + berry(698, 123, 1.61, -12)
            + cup(846, 151, 1.21, 9, "jade"),
        () => cake(140, 122, 0.99, -9) + put(275, 59, drawing, 0.87)
            + cup(334, 149, 1, 13, "coral")
            + orbitRing(529, 97, pot(13, 0, 0.73, 7, "iris"), 1.22, -19, sun)
            + citrus(699, 73, 0.75, 9, "#ec515d") + pancake(850, 120, 1.18, 16),
    ];
    const teaBag = line("M0 -59V-8", sun, 1.2)
        + path("M-10 -6L-5 -12H5L10 -6V13H-10Z", "candy", ink, 1.8)
        + spark(0, 2, 6) + dot(0, -8, 1.3, ink);
    const pairs = [[378,855],[348,604],[192,814],[81,682],[188,794]][n];
    return islandSky + put(pairs[0], 27, teaBag, 0.81, -11) + put(pairs[1], 39, teaBag, 1, 12)
        + spreads[n]();
}

// Lagoon Bathroom. The waterline is overhead. The open arches, tub and
// taps are on the floor, and everything usually in the bath is in the air.
function jelly(x, y, size, tilt, tint = "iris") {
    const skirt = many(7, i => {
        const length = 41 + (i * 23) % 46;
        const d = `M0 0C-19 20 24 ${length-27} 0 ${length}`;
        return put((i - 3) * 12, 11, line(d, "#47265e", 5.5)
            + line(d, i % 2 ? pink : "#6acecf", i % 2 ? 3.7 : 2)
            + dot(0, length, 2.6, i % 2 ? pink : mint), 1, i * -4 + 12);
    });
    const bell = path("M-65 10C-61 -72 53 -80 65 10Q68 26 48 20Q36 31 23 19Q9 32 0 18Q-14 32 -24 18Q-39 30 -48 19Q-69 27 -65 10Z", tint, ink, 2.8)
        + line("M-55 -7Q-47 -32 -21 -38M-16 -41L-10 -42", cream, 3.4)
        + line("M-60 16Q0 3 60 16", mint, 2.7) + rosette(0, -19, 0.83, cream)
        + many(5, i => dot(30 + 6 * i, -17 + i * i * 1.3, 2 + i % 2, mint)
            + dot(-30 - 6 * i, -17 + i * i * 1.3, 2 + i % 2, mint));
    return put(x, y, dot(0, 0, 97, tint === "jade" ? "lightIce" : "lightRose")
        + skirt + bell + oval(0, 12, 47, 6, "lightIce"), size, tilt);
}

function bubble(x, y, size, object = "") {
    return put(x, y, fade(0.35, dot(0, 0, 42, "iris")) + dot(0, 0, 42, "none", "#65cadf", 1.5)
        + object + line("M-35 -6Q-33 -22 -16 -31M-8 -34L-4 -35", "#b6f4db", 3.4)
        + line("M7 36Q26 34 34 13", pink, 2) + spark(-32, -25, 6), size);
}

function duck(x, y, size, tilt) {
    const shape = "M-29 -8A21 21 0 1 1 5 -12Q19 -6 39 -20C46 8 25 29 -9 24Q-44 22 -29 -8Z";
    return put(x, y, path(shape, "candy", ink, 2.6)
        + path("M-29 -26Q-32 -18 -47 -22Q-44 -8 -23 -15Z", "#fb6d4e", ink, 1.8)
        + dot(-19, -26, 3.6, ink) + dot(-20, -27, 1, cream) + oval(-10, -18, 5, 3, pink)
        + path("M-7 -1Q0 -9 13 -3L27 -8Q25 13 1 11Q-11 8 -7 -1", "#ffbb52", "#d96948", 1.6)
        + line("M-26 -36Q-18 -43 -8 -40M1 0Q8 3 16 0", cream, 2.7), size, tilt);
}

function kelp(x, y, size, angle) {
    const strand = "M0 0C-37 -25 18 -37 -10 -68T3 -105";
    return put(x, y, many(4, i => put(0, 0, line(strand, "#203352", 13)
        + line(strand, i % 2 ? "#398990" : "#8153a1", 9)
        + line("M-8 -21Q-8 -33 -2 -40", "#79b7bd", 1.8),
        [0.72,1.13,0.96,0.71][i], -44 + 31 * i)), size, angle);
}

function bath(x, y, size) {
    return put(x, y, path("M-109 -7Q-100 76 -42 69H51Q106 65 109 -7Z", "pearl", ink, 3.5)
        + oval(0, -8, 116, 19, "#83cdc6", ink, 3) + oval(0, -9, 104, 13, "#285a83")
        + path("M-108 -11Q-104 -27 -89 -23Q-76 -42 -61 -20Q-39 -30 -27 -11H20Q29 -27 44 -19Q61 -40 74 -20Q90 -31 102 -12Q42 5 -108 -11", "pearl")
        + line("M-84 9Q0 25 84 8", "#80a2cd", 4)
        + rosette(0, 38, 0.8, "#8b6eac"), size);
}

function shell(x, y, size, angle) {
    const fan = many(7, i => put(0, 6,
        oval(0, -43, 18, 51, i % 2 ? "iris" : "coral", ink, 2)
        + line("M-6 -73L-3 -32", "#ed97af", 2), i % 3 ? 1 : 0.9, (i - 3) * 20));
    return put(x, y, fan + dot(0, -13, 67, "lightIce") + dot(0, -12, 27, "pearl", ink, 2)
        + dot(-8, -24, 8, "#fcf3d0") + spark(12, -27, 5)
        + path("M-76 9Q-68 44 0 40Q67 43 76 9Q29 1 -1 12Q-43 -1 -76 9Z", "coral", ink, 3)
        + line("M-51 17Q3 30 49 17", sun, 3), size, angle);
}

function tap(x, y, size, tilt) {
    const neck = "M-49 58V-9C-49 -96 51 -96 51 -19";
    const valve = line("M-76 34H-46M-71 34V4M-85 9H-57", ink, 12)
        + line("M-76 34H-46M-71 34V4M-85 9H-57", sun, 7)
        + dot(-71, 9, 7.5, "coral", ink, 2);
    return put(x, y, valve + line(neck, ink, 29) + line(neck, "#a55862", 23)
        + line("M-54 54V-6Q-54 -73 0 -79Q42 -80 54 -39", "#ffaf63", 9)
        + line("M-58 -5Q-56 -70 -7 -82", cream, 2.5) + box(32, -33, 38, 22, ink, 5)
        + box(35, -30, 32, 15, "brass", 4) + box(-75, 48, 52, 21, ink, 4)
        + box(-72, 50, 46, 13, "brass", 3) + spark(-31, -70, 8), size, tilt);
}

function bottle(x, y, size, tilt) {
    return put(x, y, box(-12, -66, 24, 26, "brass", 4)
        + path("M-14 -47H14Q18 -31 32 -25Q42 8 25 61Q0 70 -25 61Q-42 8 -32 -25Q-18 -31 -14 -47Z", "jade", ink, 3)
        + oval(0, 12, 24, 31, "#4f478f", mint, 1.6) + duck(1, 16, 0.44, -6)
        + box(-13, -71, 41, 8, sun, 3) + line("M-27 11V-12Q-28 -23 -20 -25", mint, 3), size, tilt);
}

function lagoon(n) {
    const surf = "M0 37Q60 0 120 37" + "t120 0".repeat(7);
    const water = path(surf + "V0H0Z", "sea")
        + line(surf, "#85d5d0", 1.7) + fade(0.4, put(0, 5, line(surf, "#94c5ea", 1.3)));
    const tiles = fade(0.18, many(24, i => line(`M${i * 40} 40V235`, mint, 1))
        + many(5, i => line(`M0 ${47 + i * 40}H960`, mint, 1)));
    const shoal = many(6, i => {
        const fish = path("M-9 -1Q0 -10 13 0Q0 10 -9 1L-16 6V-5Z", i % 2 ? pink : sun)
            + dot(7, -1, 1.2, ink);
        return put(29 * i, 7 * Math.sin(2 * i), fish, 0.7 + i % 3 * 0.17, 8 - i * 3);
    });
    const spreads = [
        () => tap(99, 116, 0.61, -6) + bath(261, 162, 1.23) + jelly(270, 76, 1.03, 7)
            + bubble(427, 89, 0.99, duck(0, 4, 0.66, 12)) + kelp(527, 204, 1, 7)
            + put(576, 85, shoal, 0.89, -20) + shell(722, 155, 0.86, 7) + jelly(865, 84, 0.87, -14, "jade"),
        () => kelp(84, 201, 1.19, -4) + bottle(187, 104, 1.05, -14) + bottle(270, 133, 0.77, 8)
            + bubble(384, 83, 1.11, duck(0, 3, 0.68, 165)) + put(417, 132, shoal, 0.99, 14)
            + bath(689, 159, 1.26) + tap(671, 100, 0.9, 4) + bubble(740, 117, 0.38) + kelp(879, 192, 1.48, 8),
        () => jelly(106, 77, 0.62, -24, "jade") + shell(278, 139, 1.15, -8)
            + bubble(419, 80, 0.67) + kelp(515, 217, 1.12, 8)
            + jelly(684, 87, 1.23, 14) + bubble(843, 122, 0.91, duck(0, 2, 0.7, 3)),
        () => bath(210, 166, 1.31) + tap(243, 102, 1.11, -3)
            + put(304, 85, shoal, 1.06, 26) + jelly(516, 69, 0.67, 19)
            + bottle(646, 113, 1.13, 12) + shell(810, 144, 0.96, -13),
        () => bottle(103, 113, 1, -13) + jelly(274, 82, 1.08, -8, "jade")
            + bath(486, 158, 1.26) + duck(486, 112, 1.5, -5) + rosette(460, 46, 0.76, sun)
            + bubble(640, 68, 0.69) + put(651, 139, shoal, 1, -9)
            + kelp(846, 211, 1.21, 10) + jelly(892, 63, 0.64, 18),
    ];
    return tiles + water + many(10, i => bubble(47 + i * 96, 34 + (n * 32 + i * 43) % 125, 0.16 + i % 4 * 0.053))
        + spreads[n]();
}

// Orbit Balcony. Rotate each building about the same distant point to bend
// the skyline. The biggest mushrooms and pots sit in front of the rail.
function town(n) {
    const skyline = many(33, i => {
        const h = 33 + ((i + 2) * 97 + n * 31) % 56;
        const roof = i % 3 ? box(-12, -h-6, 6, 8, "#252146") : path(`M-18 -${h}l18 -16 18 16Z`, "#393160");
        const windows = many(6, j => box(-10 + j % 3 * 8, -h + 9 + Math.floor(j / 3) * 12, 4, 7,
            (j + i + n) % 4 === 1 ? "#d58589" : "#645494", 0.8));
        const block = box(-17, -h, 34, h + 20, i % 2 ? "#282452" : "#3c3263", 2) + roof + windows;
        return put(480, 1430, put(0, -1229, block), 1, (i - 16) * 1.46);
    });
    return skyline + path("M-10 300Q480 95 970 300V320H-10Z", "#211b42")
        + many(16, i => box(i * 63, 164, 8, 114, ink, 3))
        + box(0, 163, 960, 12, ink) + box(0, 164, 960, 3, "#653860");
}

function eclipse(x, y, size, angle) {
    const ray = path("M0 -57L-3 -61L0 -77L3 -61Z", sun) + dot(0, -81, 1.5, cream);
    return put(x, y, dot(0, 0, 130, "lightHoney") + fade(0.72, wheel(16, ray))
        + dot(0, 0, 58, "candy") + dot(0, 0, 55, "brass") + dot(-7, -4, 53, "midnight")
        + path("M-39 -10Q-1 17 35 -17Q-3 29 -39 -10Z", "#645593")
        + line("M-21 1L-25 8M-7 6V14M9 4L13 11", "#835799", 2.5)
        + spark(40, 39, 12) + spark(51, 23, 4, pink) + spark(-28, -29, 6, lilac), size, angle);
}

function terrace(x, y, size, tilt) {
    const diamonds = many(7, i => put(-45 + i * 15, 22, path("M0 -7L6 0L0 7L-6 0Z", i % 2 ? "#df775c" : sun)));
    return put(x, y, path("M-69 -8H69L57 45Q0 69 -57 45Z", "coral", ink, 3)
        + path("M-63 9Q0 13 63 9L59 32Q0 38 -59 32Z", "#76294a") + diamonds
        + box(-74, -17, 148, 19, ink, 7) + box(-71, -15, 142, 11, "#c35b4c", 5)
        + oval(0, -16, 70, 8, "#593155", "#f19366", 3)
        + line("M-57 1Q0 7 56 1", sun, 2.2), size, tilt);
}

function cap(x, y, size, tilt, color = "coral") {
    const stem = path("M-17 -68Q-9 -38 -22 -6Q1 7 23 -6Q10 -48 17 -68Z", "pearl", ink, 3)
        + path("M-16 -59Q-4 -36 -18 -8L-4 -5Q-1 -29 0 -52Z", "#6f63a4")
        + path("M-18 -36Q0 -49 19 -36L24 -28Q5 -35 -23 -28Z", "#e98e85", ink, 1.4);
    const spots = [[-40,-77,6],[-22,-94,9],[2,-109,6],[22,-95,4],[36,-78,9],[-9,-80,4]];
    return put(x, y, oval(0, -55, 90, 75, color === "jade" ? "lightIce" : "lightRose") + stem
        + path("M-66 -53C-57 -92 -29 -118 -2 -120Q49 -117 66 -53Z", color, ink, 3)
        + path("M-56 -68Q-29 -122 12 -112Q-26 -108 -56 -68", "#ffc4a7")
        + spots.map(([x,y,r])=>oval(x,y,r,r*0.72,cream)).join("")
        + oval(0, -55, 66, 14, ink) + oval(0, -56, 63, 12, sun)
        + oval(0, -57, 53, 8, cream)
        + many(11, i => line(`M${(i-5)*5} -63L${(i-5)*10} -52`, "#ee9760", 1.1))
        + oval(0, -53, 49, 22, "lightHoney") + spark(16, -78, 8), size, tilt);
}

function grove(x, y, size, tilt) {
    return put(x, y, cap(-31, -16, 0.66, -22, "iris") + cap(14, -13, 1.07, 9)
        + cap(42, -9, 0.5, 27, "jade") + terrace(0, 0, 1, 0), size, tilt);
}

function wateringCan(x, y, size, tilt) {
    const hoop = "M39 -31C96 -82 104 18 47 19M-30 -29Q-61 -108 9 -92Q42 -87 38 -26";
    return put(x, y, line(hoop, ink, 15) + line(hoop, "#318993", 9) + line(hoop, mint, 2.5)
        + path("M-42 34L-116 -41L-111 -52L-35 -3Z", "jade", ink, 3)
        + put(-114, -47, path("M-17 -15L7 -3V4L-17 17Z", "brass", ink, 2)
            + oval(-17, 1, 5, 17, "#87535e", sun, 2), 1, 33)
        + path("M-48 -32H50L58 33Q-2 52 -55 34Z", "jade", ink, 3)
        + line("M-41 24L-38 -27M-27 6V-19M40 -18L44 22", "#359497", 3)
        + oval(0, -31, 52, 9, "#274966", "#8fdcb5", 3.5) + rosette(5, 3, 1.22, "#ffda8a"), size, tilt);
}

function moth(x, y, size, angle) {
    const wing = path("M0 3Q-28 -54 -49 -39Q-49 -11 -29 3Q-47 27 -17 32L-15 43Q-3 29 0 3Z", "iris", ink, 2)
        + path("M-8 -3L-41 -30Q-14 -25 -8 -3M-11 4L-33 -5L-16 5L-22 25Z", mint)
        + dot(-30, -13, 7, "#554084", pink, 2) + spark(-30, -13, 5);
    return put(x, y, wing + mirror(wing) + line("M0 0Q-4 -17 -12 -17M0 0Q4 -17 12 -17", ink, 2.5)
        + oval(0, 5, 5, 11, "brass", ink, 2), size, angle);
}

function orbit(n) {
    const sky = many(4, i => put(103 + i * 221, 75 + 26 * Math.sin(i + n),
        dot(0, 0, 19 + i * 3, i % 2 ? "iris" : "jade") + spark(7, -19, 4), 0.58));
    const spreads = [
        () => eclipse(278, 84, 0.94, -14) + grove(100, 158, 0.93, -9)
            + cap(413, 193, 1.26, -5, "jade") + moth(529, 72, 0.78, 15)
            + wateringCan(742, 121, 1.02, -24) + cap(906, 174, 0.79, 20, "iris"),
        () => crescent(116, 80, 1.14, 9) + terrace(233, 91, 0.75, -21) + fronds(225, 85, 0.65, -14)
            + grove(377, 153, 1, 13) + moth(509, 98, 0.64, -21)
            + eclipse(679, 85, 0.99, 19) + grove(850, 143, 0.87, -13),
        () => fronds(93, 177, 0.95) + wateringCan(322, 116, 1, -35)
            + many(5, i => spark(173 - 10 * i, 140 + 8 * i, 5 - 0.51 * i, mint))
            + eclipse(491, 58, 0.59, -17) + grove(634, 161, 1.06, -4)
            + cap(832, 181, 1.28, 22) + cap(754, 189, 0.78, -12, "iris"),
        () => cap(94, 191, 1.36, 8) + moth(246, 86, 1.4, 11) + moth(349, 137, 0.53, -13)
            + crescent(466, 61, 0.93, -11) + grove(583, 143, 0.8, 12)
            + terrace(740, 112, 0.81, -17) + fronds(743, 97, 0.73, -9) + grove(889, 188, 0.82, 22),
        () => grove(129, 160, 1, -13) + moth(300, 70, 0.71, -15)
            + eclipse(468, 89, 1.12, -15) + cap(318, 198, 0.72, 6, "jade")
            + grove(655, 173, 1.18, 14) + crescent(796, 59, 0.84) + cap(894, 158, 0.82, -19, "iris"),
    ];
    return sky + town(n) + spreads[n]() + garland(784 - 92 * n, -8, 0.74, 12, pink);
}

const dreams = {
    // Each spread has its own horizon, but the ceiling and floor stay in key.
    clockwork: [clockwork, sun, "#211244", "#281e54", ["#603788","#584692","#813964","#4c448e","#8a467b"]],
    vinyl: [vinyl, pink, "#29143d", "#37204f", ["#8b355e","#9a464a","#813789","#643877","#913867"]],
    kettle: [kettle, mint, "#1b2151", "#372357", ["#297783","#3d6b6c","#406997","#8c4b76","#53649c"]],
    lagoon: [lagoon, mint, "#131949", "#25315d", ["#215782","#275d80","#514895","#1e6876","#31618b"]],
    orbit: [orbit, sun, "#261451", "#583069", ["#974879","#714b99","#5a5593","#974a7e","#b65365"]],
};

export function dreamRoom(name, [width, height]) {
    const match = /^(clockwork|vinyl|kettle|lagoon|orbit)(?:-([2-5]))?$/.exec(name);
    if (!match) throw Error("Unknown dream panorama " + name);
    const n = Number(match[2] ?? 1) - 1;
    const [draw, accent, top, base, hues] = dreams[match[1]];
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 270" width="${width}" height="${height}"
        stroke-linejoin="round" stroke-linecap="round">
        <defs>${dyes}${ramp("sky", top, hues[n], base)}</defs>
        ${heavens(n, accent)}${draw(n)}${border(accent)}${box(0, 100, 960, 170, "veil")}
    </svg>`;
}
