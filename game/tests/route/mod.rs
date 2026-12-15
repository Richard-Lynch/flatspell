//! Input-only playthrough. All decisions use normal buttons, including the
//! showcase in the shipped builds. Each route lists jumps, casts and slides.
use flatspell::{Game, Input};
type Route = (&'static [(f32, f32)], &'static [f32], &'static [(f32, f32)]);

pub fn input(game: &Game) -> Input {
    plan(game, if game.room_index < 2 { 2 } else { 3 })
}

pub fn plan(game: &Game, branches: u8) -> Input {
    // Take off at the indicated (surface height, world x). The height makes
    // it possible to pass under an alternative route without jumping twice.
    let (launches, casts, slides): Route = match game.room_index {
        0 => (
            &[
                (36., 107.),
                (82., 227.),
                (36., 515.),
                (84., 624.),
                (36., 1185.),
                (80., 1293.),
                (127., 1455.),
                (36., 1714.),
                (36., 1987.),
                (88., 2101.),
                (132., 2221.),
                (172., 2351.),
                (110., 2526.),
                (36., 2964.),
                (82., 3121.),
                (91., 3297.),
                (36., 3520.),
                (142., 3410.),
                (36., 3555.),
                (36., 3879.),
                (84., 3974.),
                (129., 4157.),
                (85., 4350.),
                (132., 4478.),
            ],
            &[
                448., 654., 1064., 1448., 1850., 2350., 2825., 3178., 3797., 4066., 4200., 4550.,
            ],
            &[(980., 985.), (2790., 2795.)],
        ),
        1 => (
            &[
                (36., 176.),
                (78., 292.),
                (122., 424.),
                (36., 630.),
                (94., 722.),
                (36., 994.),
                (161., 1337.),
                (126., 1562.),
                (160., 1722.),
                (36., 2015.),
                (90., 2089.),
                (132., 2248.),
                (174., 2396.),
                (133., 2560.),
                (80., 2690.),
                (36., 2942.),
                (156., 3226.),
                (124., 3412.),
                (87., 3610.),
                (36., 3932.),
                (83., 4030.),
                (158., 4340.),
                (114., 4538.),
            ],
            &[
                76., 391., 574., 933., 1284., 1446., 1726., 2090., 2706., 2838., 3340., 3869.,
                4039., 4580.,
            ],
            &[
                (1920., 1925.),
                (1937., 2013.),
                (3810., 3815.),
                (3856., 3930.),
                (4679., 4684.),
            ],
        ),
        2 => (
            &[
                (36., 96.),
                (82., 246.),
                (128., 376.),
                (36., 625.),
                (93., 730.),
                (36., 991.),
                (90., 1142.),
                (130., 1279.),
                (172., 1425.),
                (96., 1587.),
                (142., 1920.),
                (106., 2099.),
                (77., 2278.),
                (125., 2420.),
                (172., 2550.),
                (94., 2722.),
                (82., 2880.),
                (167., 3205.),
                (148., 3392.),
                (117., 3585.),
                (170., 3910.),
                (82., 4052.),
                (137., 4196.),
                (93., 4372.),
                (144., 4509.),
            ],
            &[
                310., 564., 742., 947., 1100., 1444., 1648., 1891., 2124., 2292., 2709., 3345.,
                3565., 3890., 4200., 4411., 4547.,
            ],
            &[],
        ),
        3 => (
            &[
                (36., 110.),
                (80., 236.),
                (126., 386.),
                (107., 652.),
                (36., 1035.),
                (88., 1151.),
                (36., 1696.),
                (76., 1818.),
                (36., 2460.),
                (73., 3108.),
                (106., 3418.),
                (36., 3724.),
                (87., 3821.),
                (98., 4178.),
                (152., 4340.),
            ],
            &[
                131., 318., 512., 730., 881., 1100., 1311., 1495., 1618., 1776., 1976., 2134.,
                2391., 2576., 2752., 2924., 3113., 3327., 3506., 3704., 3910., 4080., 4277., 4484.,
                4639.,
            ],
            &[],
        ),
        4 => (
            &[
                (36., 112.),
                (81., 223.),
                (127., 367.),
                (36., 1431.),
                (90., 1564.),
                (81., 1816.),
                (122., 1977.),
                (166., 2123.),
                (36., 2703.),
                (81., 2812.),
                (135., 2960.),
                (113., 3300.),
                (72., 3450.),
                (127., 3617.),
                (169., 4214.),
            ],
            &[
                104., 277., 493., 654., 802., 1024., 1203., 1332., 1558., 1768., 1930., 2101.,
                2303., 2481., 2684., 2855., 3068., 3234., 3424., 3552., 3711., 3928., 4108., 4307.,
                4488., 4641.,
            ],
            &[(2620., 2625.)],
        ),
        _ => panic!("Add a sequence for {}", game.room.name),
    };
    let p = &game.player;
    let mut jump = p.grounded
        && launches
            .iter()
            .any(|&(height, x)| p.y == height && (x..x + 38.).contains(&p.x));

    // Take the high path whenever we have a sign, unless this is the
    // under-sofa crossing in the demo. Low routes use a shorter hop.
    let mut hold = true;
    for (i, route) in game.room.routes.iter().enumerate() {
        let sign = route.entry;
        let climb = branches & (1 << i) != 0;
        if climb && p.grounded && p.y == sign.y && (p.x - sign.x).abs() < 64. {
            jump = p.x >= sign.x;
        }
        if !climb
            && (game.room_index == 0 || (game.room_index == 2 && i == 1))
            && (sign.x..sign.x + 72.).contains(&p.x)
            && p.y >= sign.y
        {
            hold = p.vy > 305.;
        }
        for ledge in &route.platforms {
            if p.grounded
                && p.y == ledge.top()
                && (ledge.x - 7. ..=ledge.x + 7. + ledge.w).contains(&p.x)
            {
                jump = climb
                    && ledge.x < route.checkpoint.x
                    && ledge.top() < route.checkpoint.y
                    && p.x >= ledge.x + ledge.w - 24.;
            }
        }
    }
    let near = |x: &f32| (*x..*x + 5.).contains(&p.x);
    // A wet crossing must stay dry until both feet are through. If we're
    // on an upper path, keep moving over the brass fittings instead.
    let wait = game.room_index == 3
        && p.grounded
        && game.room.hazards.iter().any(|h| {
            matches!(h.kind, flatspell::HazardKind::Tap { .. })
                && p.y < h.y + h.h
                && (20. ..45.).contains(&(h.x - p.x))
                && !(1..=43)
                    .all(|offset| h.frame(game.tick + offset) == flatspell::HazardFrame::Dry)
        });
    Input {
        axis: if wait { 0. } else { 1. },
        jump,
        jump_held: jump || p.vy > 0. && hold,
        attack: casts.iter().any(near),
        // One press on each approach. Recoil changes the next landing.
        melee: (p.swing.is_none()
            && match game.room_index {
                0 => near(&671.),
                1 => near(&620.) || near(&2863.),
                3 => near(&897.) || near(&1597.),
                4 => near(&4578.),
                _ => false,
            })
        .then_some(flatspell::Direction::Forward),
        switch: game.tick == 120,
        crouch: slides
            .iter()
            .any(|&(start, end)| (start..end).contains(&p.x)),
        upcast: game.room_index == 0 && near(&1272.),
    }
}
