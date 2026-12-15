//! Local visibility graph for one enemy. A route is only a promise about the
//! current room: keep its first leg, then replan against the next snapshot.
use crate::{
    ENEMY_HALF_WIDTH as HALF, EnemyKind, Room,
    behaviour::{Leg, Limits, Point},
};

fn position(room: &Room, kind: EnemyKind, limits: Limits, at: Point, standing: bool) -> bool {
    let head = at.y + kind.height();
    if !(limits.left..=limits.right).contains(&at.x)
        || !(HALF..=room.width - HALF).contains(&at.x)
        || !(room.floor..=room.height - kind.height()).contains(&at.y)
    {
        return false;
    }
    let overlaps = |x: f32, y: f32, w: f32, h: f32| {
        at.x > x - HALF && at.x < x + w + HALF && at.y < y + h && head > y
    };
    if room
        .hazards
        .iter()
        .any(|h| overlaps(h.x, h.y, h.footprint(), h.h))
    {
        return false;
    }
    let mut supported = !standing || kind != EnemyKind::Bunny || at.y == room.floor;
    for p in &room.platforms {
        let p = p.envelope();
        if (standing || kind != EnemyKind::Bunny || p.solid) && overlaps(p.x, p.y, p.w, p.h) {
            return false;
        }
        supported |= p.swing() == 0. && at.y == p.top() && (p.x..=p.x + p.w).contains(&at.x);
    }
    supported
}

/// During a hop the bunny may pass up through a one-way surface.
pub(crate) fn open(room: &Room, kind: EnemyKind, limits: Limits, at: Point) -> bool {
    position(room, kind, limits, at, false)
}

/// At rest, require headroom and support under the centre of the feet.
pub(crate) fn valid(room: &Room, kind: EnemyKind, limits: Limits, at: Point) -> bool {
    position(room, kind, limits, at, true)
}

pub(crate) fn landing(room: &Room, kind: EnemyKind, limits: Limits, at: Point) -> Option<Point> {
    if kind != EnemyKind::Bunny {
        return valid(room, kind, limits, at).then_some(at);
    }
    std::iter::once(room.floor)
        .chain(
            room.platforms
                .iter()
                .filter(|p| (p.x..=p.x + p.w).contains(&at.x))
                .map(|p| p.top()),
        )
        .filter(|&y| y <= at.y)
        .map(|y| Point::new(at.x, y))
        .filter(|&p| valid(room, kind, limits, p))
        .max_by(|a, b| a.y.total_cmp(&b.y))
}

pub(crate) fn clear(room: &Room, kind: EnemyKind, limits: Limits, leg: Leg) -> bool {
    valid(room, kind, limits, leg.from)
        && valid(room, kind, limits, leg.to)
        && traversable(room, kind, limits, leg)
}

/// Both endpoints have already been checked. Intersect the entire swept
/// body, including obstacles narrower than the distance travelled in a tick.
fn traversable(room: &Room, kind: EnemyKind, limits: Limits, leg: Leg) -> bool {
    let Leg { from, to, lift } = leg;
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    if !(0.0..=room.height).contains(&lift) {
        return false;
    }
    if kind == EnemyKind::Bunny {
        if lift == 0. {
            // A walk cannot bridge a gap or change elevation.
            if dy != 0.
                || (from.y != room.floor
                    && !room.platforms.iter().any(|p| {
                        p.top() == from.y
                            && p.x <= from.x.min(to.x)
                            && p.x + p.w >= from.x.max(to.x)
                    }))
            {
                return false;
            }
        } else if dx.abs() > limits.span
            || dy > limits.rise
            || -dy > limits.drop
            || lift > limits.rise
            || dy > 4. * lift
        {
            // At landing the feet must already be descending.
            return false;
        }
    }

    // x is linear and y is concave. Over the interval of horizontal overlap,
    // y reaches its minimum at an end and its maximum at the clipped apex.
    let peak = if lift == 0. {
        if dy > 0. { 1. } else { 0. }
    } else {
        (0.5 + dy / (8. * lift)).clamp(0., 1.)
    };
    // Use authored endpoint heights exactly, including fractional shelves.
    let feet = |t| if t == 1. { to.y } else { leg.at(t).y };
    if feet(peak) + kind.height() > room.height {
        return false;
    }
    let hits = |x: f32, y: f32, w: f32, h: f32, one_way: bool| {
        let left = x - HALF;
        let right = x + w + HALF;
        if from.x.max(to.x) <= left || from.x.min(to.x) >= right {
            return false;
        }
        let (start, end) = if dx == 0. {
            (0., 1.)
        } else {
            let a = (left - from.x) / dx;
            let b = (right - from.x) / dx;
            (a.min(b).max(0.), a.max(b).min(1.))
        };
        let last = feet(end);
        let high = feet(peak.clamp(start, end));
        let top = y + h;
        if one_way && high >= top {
            // Crossing the top on the way up is fine. On the way down
            // we must land there or leave the edge before falling below.
            return last < top;
        }
        feet(start).min(last) < top && high + kind.height() > y
    };
    !room
        .hazards
        .iter()
        .any(|h| hits(h.x, h.y, h.footprint(), h.h, false))
        && !room
            .platforms
            .iter()
            .map(|p| p.envelope())
            .any(|p| hits(p.x, p.y, p.w, p.h, kind == EnemyKind::Bunny && !p.solid))
}

// Try a straight walk/flight, a short hop and a full jump. Ground jump
// limits don't constrain a flyer. A hard ceiling still applies to both.
fn connect(room: &Room, kind: EnemyKind, limits: Limits, from: Point, to: Point) -> Option<Leg> {
    let allowed = |lift| {
        let leg = Leg { from, to, lift };
        traversable(room, kind, limits, leg).then_some(leg)
    };
    if let Some(leg) = allowed(0.) {
        return Some(leg);
    }
    if kind != EnemyKind::Bunny {
        return None;
    }
    let short = (18. + (to.y - from.y).abs() * 0.25).min(limits.rise);
    allowed(short).or_else(|| allowed(limits.rise))
}

/// No grid proportional to the length of the room. Probe floor takeoffs
/// outside a block, and the ends and middle of each landing surface.
/// For flight, the corners are expanded by the size of the creature.
fn landmarks(room: &Room, kind: EnemyKind, limits: Limits, mut add: impl FnMut(Point)) {
    if kind == EnemyKind::Bunny {
        for p in &room.platforms {
            if p.swing() > 0. {
                continue;
            }
            let left = p.x.max(limits.left);
            let right = (p.x + p.w).min(limits.right);
            if left <= right {
                for x in [left, (left + right) * 0.5, right] {
                    add(Point::new(x, p.top()));
                }
            }
        }
    }
    let mut obstacle = |x: f32, y: f32, w: f32, h: f32| {
        if x > limits.right + HALF + 24. || x + w < limits.left - HALF - 24. {
            return;
        }
        for (edge, side) in [(x, -1.), (x + w, 1.)] {
            let outside = edge + side * HALF;
            if kind == EnemyKind::Bunny {
                let spare = ((limits.span - w) * 0.5 - HALF).clamp(0., 24.);
                for pad in [spare, 18.] {
                    let launch = (outside + side * pad).clamp(limits.left, limits.right);
                    add(Point::new(launch, room.floor));
                }
            } else {
                add(Point::new(outside, y + h));
                add(Point::new(outside, y - kind.height()));
            }
        }
    };
    for h in &room.hazards {
        obstacle(h.x, h.y, h.footprint(), h.h);
    }
    for p in &room.platforms {
        let p = p.envelope();
        obstacle(p.x, p.y, p.w, p.h);
    }
}

struct Node {
    at: Point,
    cost: f32,
    first: Option<Leg>,
    closed: bool,
}

/// A* with Euclidean edge costs and a straight-line lower bound. An expansion
/// includes the direct edge to the exact goal. Never chase a partial path.
pub(crate) fn plan(
    room: &Room,
    kind: EnemyKind,
    limits: Limits,
    from: Point,
    goal: Point,
) -> Option<Leg> {
    if limits.budget == 0
        || (from.x == goal.x && from.y == goal.y)
        || !valid(room, kind, limits, from)
        || !valid(room, kind, limits, goal)
    {
        return None;
    }
    let edge = |a, b| connect(room, kind, limits, a, b);
    if let Some(leg) = edge(from, goal) {
        return Some(leg);
    }
    if limits.budget == 1 {
        return None;
    }
    // Only build the graph on a detour. Insertion order breaks ties,
    // independent of hash seeds, platform or wall clock.
    const CAP: usize = 128;
    let mut nodes: Vec<Node> = Vec::with_capacity(24);
    landmarks(room, kind, limits, |at| {
        if nodes.len() < CAP
            && (at.x != from.x || at.y != from.y)
            && !nodes.iter().any(|n| n.at.x == at.x && n.at.y == at.y)
            && valid(room, kind, limits, at)
        {
            nodes.push(Node {
                at,
                cost: f32::INFINITY,
                first: None,
                closed: false,
            });
        }
    });

    let (mut at, mut cost, mut first) = (from, 0., None);
    for _ in 1..limits.budget {
        let mut best = None;
        let mut score = f32::INFINITY;
        for (index, node) in nodes.iter_mut().enumerate() {
            if node.closed {
                continue;
            }
            let via = cost + at.distance(node.at);
            if via < node.cost
                && let Some(leg) = edge(at, node.at)
            {
                node.first = first.or(Some(leg));
                node.cost = via;
            }
            let estimate = node.cost + node.at.distance(goal);
            if estimate < score {
                score = estimate;
                best = Some(index);
            }
        }
        let next = &mut nodes[best?];
        next.closed = true;
        (at, cost, first) = (next.at, next.cost, next.first);
        if edge(at, goal).is_some() {
            return first;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        EnemyKind::{Bunny, Moth, Wisp},
        Hazard, HazardKind, Platform, PlatformKind,
    };

    fn setup() -> (Room, Limits) {
        let mut room = Room::load(0);
        room.height = 270.;
        room.platforms.clear();
        room.hazards.clear();
        room.floor = 36.;
        (
            room,
            Limits {
                left: 20.,
                right: 340.,
                rise: 56.,
                span: 110.,
                drop: 82.,
                budget: 64,
            },
        )
    }

    fn shelf(x: f32, y: f32, w: f32) -> Platform {
        Platform {
            kind: PlatformKind::Shelf,
            x,
            y,
            w,
            h: 10.,
            solid: false,
        }
    }

    #[test]
    fn climb_via_a_box_or_wait_when_the_search_cannot_finish() {
        let (mut room, limits) = setup();
        room.platforms.push(Platform {
            kind: PlatformKind::Box,
            x: 100.,
            y: 36.,
            w: 60.,
            h: 46.,
            solid: true,
        });
        room.platforms.push(shelf(166., 120., 59.));
        let start = Point::new(50., 36.);
        let goal = Point::new(204., 130.);
        assert!(
            plan(
                &room,
                Bunny,
                Limits {
                    budget: 1,
                    ..limits
                },
                start,
                goal
            )
            .is_none()
        );
        let first = plan(&room, Bunny, limits, start, goal).unwrap();
        assert_eq!(first.to.y, 82.);
        assert!(first.lift > 0. && clear(&room, Bunny, limits, first));
        let second = plan(&room, Bunny, limits, first.to, goal).unwrap();
        assert_eq!((second.to.x, second.to.y), (goal.x, goal.y));
        assert!(clear(&room, Bunny, limits, second));
        room.platforms[0].h = 70.;
        assert!(plan(&room, Bunny, limits, start, goal).is_none());
    }

    #[test]
    fn jump_through_a_shelf_but_drop_only_past_its_edge() {
        let (mut room, limits) = setup();
        room.platforms.push(shelf(80., 76., 100.));
        let below = Point::new(120., 36.);
        let top = landing(&room, Bunny, limits, Point::new(120., 100.)).unwrap();
        assert_eq!(top.y, 86.);
        let up = plan(&room, Bunny, limits, below, top).unwrap();
        assert!(!clear(&room, Moth, limits, up));
        assert!(valid(&room, Moth, limits, Point::new(120., 62.)));
        assert!(open(&room, Bunny, limits, up.at(0.3)));
        assert!(clear(&room, Bunny, limits, up));
        assert!(!clear(
            &room,
            Bunny,
            limits,
            Leg {
                from: top,
                to: below,
                lift: 40.
            }
        ));
        let down = Leg {
            from: top,
            to: Point::new(220., 36.),
            lift: 56.,
        };
        assert!(clear(&room, Bunny, limits, down));
        assert!(!clear(
            &room,
            Bunny,
            Limits {
                drop: 49.,
                ..limits
            },
            down
        ));
        assert!(!valid(&room, Bunny, limits, Point::new(220., 86.)));
        room.platforms.push(shelf(200., 50., 40.));
        assert!(!valid(&room, Bunny, limits, down.to));
    }

    #[test]
    fn enemies_allow_for_the_far_end_of_a_moving_rail() {
        let (mut room, limits) = setup();
        room.hazards.push(Hazard {
            kind: HazardKind::Rail {
                travel: 62,
                ticks: 80,
                offset: 0,
            },
            x: 84.,
            y: 120.,
            w: 20.,
            h: 16.,
        });
        let start = Point::new(155., 78.);
        let goal = Point::new(155., 164.);
        let through = Leg {
            from: start,
            to: goal,
            lift: 0.,
        };
        assert!(!valid(&room, Moth, limits, Point::new(155., 116.)));
        assert!(!clear(&room, Moth, limits, through));
        let first = plan(&room, Moth, limits, start, goal).unwrap();
        assert!(first.to.x >= 175. && clear(&room, Moth, limits, first));
        room.hazards.clear();
        assert!(clear(&room, Moth, limits, through));
    }

    #[test]
    fn a_flyer_routes_over_a_block_and_rechecks_changed_hazards() {
        let (mut room, limits) = setup();
        room.platforms.push(Platform {
            kind: PlatformKind::Box,
            x: 110.,
            y: 36.,
            w: 50.,
            h: 90.,
            solid: true,
        });
        let start = Point::new(65., 65.);
        let goal = Point::new(220., 65.);
        let first = plan(&room, Moth, limits, start, goal).unwrap();
        assert!(first.to.y >= 126. && clear(&room, Moth, limits, first));
        room.hazards.push(Hazard {
            kind: HazardKind::Steam,
            x: 100.,
            y: 118.,
            w: 70.,
            h: 152.,
        });
        assert!(!clear(&room, Moth, limits, first));
        assert!(plan(&room, Moth, limits, start, goal).is_none());
        room.height = 520.;
        let above = plan(&room, Moth, limits, start, goal).unwrap();
        assert!(above.to.y >= 270. && clear(&room, Moth, limits, above));
        room.hazards[0].x = 260.;
        let retry = plan(&room, Moth, limits, start, goal).unwrap();
        assert_eq!((retry.to.x, retry.to.y), (first.to.x, first.to.y));
        let across = plan(&room, Moth, limits, retry.to, goal).unwrap();
        let end = plan(&room, Moth, limits, across.to, goal).unwrap();
        assert_eq!((end.to.x, end.to.y), (goal.x, goal.y));
    }

    #[test]
    fn never_skip_a_thin_obstacle_or_the_peak_of_a_jump() {
        let (mut room, limits) = setup();
        room.hazards.push(Hazard {
            kind: HazardKind::Arc,
            x: 133.,
            y: 81.,
            w: 0.1,
            h: 1.,
        });
        let from = Point::new(40., 36.);
        let to = Point::new(145., 36.);
        // The feet peak near x=93. A hazard over x=133 misses this hop.
        let hop = Leg {
            from,
            to,
            lift: 30.,
        };
        assert!(clear(&room, Bunny, limits, hop));
        room.hazards[0].x = 93.;
        assert!(!clear(&room, Bunny, limits, hop));
        let high = Point::new(280., 245.);
        assert!(!clear(
            &room,
            Wisp,
            limits,
            Leg {
                from: high,
                to: Point::new(300., 245.),
                lift: 8.
            }
        ));
        assert!(landing(&room, Moth, limits, Point::new(341., 80.)).is_none());
    }
}
