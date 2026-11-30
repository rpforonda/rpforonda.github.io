//! Animated court diagrams, so every drill can be shown without a connection.
//!
//! A diagram is a short text: commands separated by `;`, each made of words
//! separated by spaces. Points are `x,y` in meters on the court.
//!
//! ```text
//! court vb            vb (full volleyball court, net across the middle),
//!                     vbh (near half and the net), bbh (basketball half
//!                     court, basket at the top), bbf (full basketball court)
//! dur 4               seconds for one loop (default 4)
//! A S 4,13 6,15       team A player labelled S, moving through the points
//! B H 4,3             team B player (other colour); one point = stands still
//! C C 2,6             coach
//! o 1,1 3,1           cones (static)
//! t 7,16              targets (static)
//! ball 4,13 4,3 4,13  the ball's path
//! ```
//!
//! Volleyball: x runs 0 to 9 across the court, y 0 to 18 from the far end
//! line to the near one, the net at y = 9. Basketball: x 0 to 15 across, y 0
//! at the baseline under the top basket (basket at 7.5,1.6), half court at 14,
//! the far baseline at 28.
//!
//! Every moving thing visits its points in equal time steps, so a player and
//! the ball listed with the same number of points stay in step. A list should
//! end where it starts so the loop doesn't jump.

/// SVG units per meter.
const S: f32 = 10.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Court {
    Volleyball,
    VolleyballHalf,
    BasketballHalf,
    BasketballFull,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    TeamA,
    TeamB,
    Coach,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Mover {
    pub kind: Kind,
    pub label: String,
    pub path: Vec<(f32, f32)>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Diagram {
    pub court: Court,
    pub dur: f32,
    pub movers: Vec<Mover>,
    pub cones: Vec<(f32, f32)>,
    pub targets: Vec<(f32, f32)>,
    pub ball: Vec<(f32, f32)>,
}

fn point(word: &str) -> Result<(f32, f32), String> {
    let (x, y) = word.split_once(',').ok_or_else(|| format!("'{word}' is not x,y"))?;
    let x: f32 = x.parse().map_err(|_| format!("bad x in '{word}'"))?;
    let y: f32 = y.parse().map_err(|_| format!("bad y in '{word}'"))?;
    Ok((x, y))
}

fn points<'a>(words: impl Iterator<Item = &'a str>) -> Result<Vec<(f32, f32)>, String> {
    words.map(point).collect()
}

pub fn parse(src: &str) -> Result<Diagram, String> {
    let mut court = None;
    let mut d = Diagram {
        court: Court::Volleyball,
        dur: 4.0,
        movers: Vec::new(),
        cones: Vec::new(),
        targets: Vec::new(),
        ball: Vec::new(),
    };
    for cmd in src.split(';').map(str::trim).filter(|c| !c.is_empty()) {
        let mut words = cmd.split_whitespace();
        let head = words.next().unwrap_or_default();
        match head {
            "court" => {
                court = Some(match words.next() {
                    Some("vb") => Court::Volleyball,
                    Some("vbh") => Court::VolleyballHalf,
                    Some("bbh") => Court::BasketballHalf,
                    Some("bbf") => Court::BasketballFull,
                    other => return Err(format!("unknown court {other:?}")),
                })
            }
            "dur" => {
                d.dur = words
                    .next()
                    .and_then(|w| w.parse().ok())
                    .filter(|s: &f32| *s >= 1.0 && *s <= 20.0)
                    .ok_or("dur needs 1 to 20 seconds")?
            }
            "A" | "B" | "C" => {
                let kind = match head {
                    "A" => Kind::TeamA,
                    "B" => Kind::TeamB,
                    _ => Kind::Coach,
                };
                let label = words.next().ok_or("a player needs a label")?;
                if label.contains(',') || label.chars().count() > 3 {
                    return Err(format!("label '{label}' should be 1 to 3 letters"));
                }
                let path = points(words)?;
                if path.is_empty() {
                    return Err(format!("player {label} has no position"));
                }
                d.movers.push(Mover { kind, label: label.to_string(), path });
            }
            "o" => d.cones.extend(points(words)?),
            "t" => d.targets.extend(points(words)?),
            "ball" => d.ball = points(words)?,
            other => return Err(format!("unknown command '{other}'")),
        }
    }
    d.court = court.ok_or("missing court")?;
    if d.movers.is_empty() {
        return Err("no players".into());
    }
    let (x0, y0, x1, y1) = d.bounds();
    let inside = |&(x, y): &(f32, f32)| x >= x0 && x <= x1 && y >= y0 && y <= y1;
    let all = d.movers.iter().flat_map(|m| &m.path).chain(&d.cones).chain(&d.targets).chain(&d.ball);
    if let Some(p) = all.clone().find(|p| !inside(p)) {
        return Err(format!("point {p:?} is off the picture"));
    }
    Ok(d)
}

impl Diagram {
    /// The area drawn, in meters: x0, y0, x1, y1.
    pub fn bounds(&self) -> (f32, f32, f32, f32) {
        match self.court {
            Court::Volleyball => (-2.5, -3.0, 11.5, 21.0),
            Court::VolleyballHalf => (-2.5, 5.0, 11.5, 21.0),
            Court::BasketballHalf => (-1.0, -1.0, 16.0, 15.0),
            Court::BasketballFull => (-1.0, -1.0, 16.0, 29.0),
        }
    }
}

fn f(v: f32) -> String {
    // One decimal is plenty at 10 units per meter.
    let s = format!("{:.1}", v * S);
    s.strip_suffix(".0").map(str::to_string).unwrap_or(s)
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn court_svg(court: Court) -> String {
    let mut s = String::new();
    match court {
        Court::Volleyball | Court::VolleyballHalf => {
            let (top, net_label) = if court == Court::Volleyball { (0.0, true) } else { (5.0, false) };
            // Floor of the court itself, then lines.
            s += &format!(
                r#"<rect class="floor" x="0" y="{}" width="90" height="{}"/>"#,
                f(top),
                f(18.0 - top)
            );
            if court == Court::Volleyball {
                s += r#"<rect class="line" x="0" y="0" width="90" height="180"/>"#;
                s += r#"<line class="line" x1="0" y1="60" x2="90" y2="60"/>"#;
            } else {
                s += r#"<path class="line" d="M0 50 V180 H90 V50"/>"#;
            }
            s += r#"<line class="line" x1="0" y1="120" x2="90" y2="120"/>"#;
            s += r#"<line class="net" x1="-8" y1="90" x2="98" y2="90"/>"#;
            let _ = net_label;
        }
        Court::BasketballHalf | Court::BasketballFull => {
            let len = if court == Court::BasketballFull { 280 } else { 140 };
            s += &format!(r#"<rect class="floor" x="0" y="0" width="150" height="{len}"/>"#);
            s += &format!(r#"<rect class="line" x="0" y="0" width="150" height="{len}"/>"#);
            let end = |flip: bool| -> String {
                // y measured from this end's baseline.
                let y = |v: f32| if flip { f(28.0 - v) } else { f(v) };
                let sweep_arc = if flip { 1 } else { 0 };
                let sweep_ft = if flip { 0 } else { 1 };
                format!(
                    concat!(
                        r#"<path class="line" d="M50.5 {b} V{k} H99.5 V{b}"/>"#,
                        r#"<path class="line" d="M57 {k} A18 18 0 0 {ft} 93 {k}"/>"#,
                        r#"<path class="line" d="M9 {b} V{c} A67.5 67.5 0 0 {arc} 141 {c} V{b}"/>"#,
                        r#"<line class="rim" x1="66" y1="{bb}" x2="84" y2="{bb}"/>"#,
                        r#"<circle class="rim" cx="75" cy="{h}" r="2.3"/>"#
                    ),
                    b = y(0.0),
                    k = y(5.8),
                    c = y(2.99),
                    bb = y(1.2),
                    h = y(1.575),
                    arc = sweep_arc,
                    ft = sweep_ft,
                )
            };
            s += &end(false);
            if court == Court::BasketballFull {
                s += r#"<line class="line" x1="0" y1="140" x2="150" y2="140"/>"#;
                s += r#"<circle class="line" cx="75" cy="140" r="18"/>"#;
                s += &end(true);
            } else {
                s += r#"<path class="line" d="M57 140 A18 18 0 0 1 93 140"/>"#;
            }
        }
    }
    s
}

/// `animateMotion` for a list of points visited in equal time steps. The
/// element it sits in is drawn at the origin.
fn motion(path: &[(f32, f32)], dur: f32) -> String {
    let lengths: Vec<f32> = path
        .windows(2)
        .map(|w| ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt())
        .collect();
    let total: f32 = lengths.iter().sum();
    let d: String = path
        .iter()
        .enumerate()
        .map(|(i, p)| format!("{}{} {}", if i == 0 { "M" } else { " L" }, f(p.0), f(p.1)))
        .collect();
    let n = path.len() - 1;
    let mut acc = 0.0;
    let mut key_points = vec!["0".to_string()];
    for l in &lengths {
        acc += l;
        key_points.push(format!("{:.4}", (acc / total).min(1.0)));
    }
    let key_times: Vec<String> = (0..=n).map(|i| format!("{:.4}", i as f32 / n as f32)).collect();
    format!(
        r#"<animateMotion dur="{dur}s" repeatCount="indefinite" calcMode="linear" path="{d}" keyPoints="{}" keyTimes="{}"/>"#,
        key_points.join(";"),
        key_times.join(";"),
    )
}

fn moves(path: &[(f32, f32)]) -> bool {
    path.windows(2).any(|w| w[0] != w[1])
}

/// Where a thing is drawn: at its first point when it stands still or the
/// animation is off, at the origin (moved by `animateMotion`) when animated.
fn place(path: &[(f32, f32)], animate: bool, dur: f32) -> (String, String) {
    if animate && moves(path) {
        (String::new(), motion(path, dur))
    } else {
        (format!(r#" transform="translate({} {})""#, f(path[0].0), f(path[0].1)), String::new())
    }
}

fn trail(path: &[(f32, f32)], class: &str) -> String {
    if !moves(path) {
        return String::new();
    }
    let pts: Vec<String> = path.iter().map(|p| format!("{},{}", f(p.0), f(p.1))).collect();
    format!(r#"<polyline class="{class}" points="{}"/>"#, pts.join(" "))
}

/// The whole diagram as an SVG element. `animate` false draws everything at
/// its first point, with the routes as dotted lines.
pub fn svg(d: &Diagram, animate: bool, title: &str) -> String {
    // Pad the allowed area so a player or ball on its edge isn't cut in half.
    let (x0, y0, x1, y1) = d.bounds();
    let (x0, y0, x1, y1) = (x0 - 0.7, y0 - 0.7, x1 + 0.7, y1 + 0.7);
    let mut s = format!(
        r#"<svg class="court" viewBox="{} {} {} {}" role="img" aria-label="{}" xmlns="http://www.w3.org/2000/svg">"#,
        f(x0),
        f(y0),
        f(x1 - x0),
        f(y1 - y0),
        esc(title)
    );
    s += &court_svg(d.court);
    for m in &d.movers {
        s += &trail(&m.path, "trail");
    }
    s += &format!(r#"<g transform="translate(3.6 -3.6)">{}</g>"#, trail(&d.ball, "trail ball-trail"));
    for &(x, y) in &d.targets {
        s += &format!(r#"<rect class="target" x="{}" y="{}" width="16" height="16" rx="2"/>"#, f(x - 0.8), f(y - 0.8));
    }
    for &(x, y) in &d.cones {
        s += &format!(r#"<path class="cone" d="M{} {} l-3.5 6 h7 z"/>"#, f(x), f(y - 0.3));
    }
    for m in &d.movers {
        let (at, anim) = place(&m.path, animate, d.dur);
        let class = match m.kind {
            Kind::TeamA => "p a",
            Kind::TeamB => "p b",
            Kind::Coach => "p coach",
        };
        s += &format!(
            r#"<g class="{class}"{at}><circle r="5.5"/><text y="2.2">{}</text>{anim}</g>"#,
            esc(&m.label)
        );
    }
    if !d.ball.is_empty() {
        let (at, anim) = place(&d.ball, animate, d.dur);
        // Held a little up and to the right of its spot, so a player standing
        // there with the ball still shows their label.
        s += &format!(r#"<g transform="translate(3.6 -3.6)"><g class="ball"{at}><circle r="2.6"/>{anim}</g></g>"#);
    }
    s += "</svg>";
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Sport;

    #[test]
    fn every_drill_diagram_parses() {
        for sport in Sport::ALL {
            for drill in sport.drills() {
                let d = parse(drill.diagram).unwrap_or_else(|e| panic!("{}: {e}", drill.id));
                let vb = matches!(d.court, Court::Volleyball | Court::VolleyballHalf);
                assert_eq!(vb, sport == Sport::Volleyball, "{} is drawn on the wrong court", drill.id);
                let svg = svg(&d, true, drill.name);
                assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
                assert!(!svg.contains("NaN"), "{} makes NaN", drill.id);
            }
        }
    }

    #[test]
    fn moving_things_animate_and_still_ones_do_not() {
        let d = parse("court vb; A P 4,14 4,16 4,14; B Q 4,4; ball 4,14 4,4 4,14").unwrap();
        let s = svg(&d, true, "t");
        assert_eq!(s.matches("<animateMotion").count(), 2);
        assert!(s.contains(r#"keyPoints="0;0.5000;1.0000""#));
        let still = svg(&d, false, "t");
        assert!(!still.contains("animateMotion"));
        assert!(still.contains("translate(40 140)"));
    }

    #[test]
    fn bad_diagrams_are_rejected() {
        assert!(parse("A P 1,1").is_err(), "no court");
        assert!(parse("court vb").is_err(), "no players");
        assert!(parse("court vb; A P 40,1").is_err(), "off the picture");
        assert!(parse("court vb; A P 1;1").is_err(), "bad point");
        assert!(parse("court xx; A P 1,1").is_err(), "bad court");
        assert!(parse("court vb; Z P 1,1").is_err(), "bad command");
    }

    #[test]
    fn labels_are_escaped() {
        let d = parse("court vb; A <b 1,1").unwrap();
        assert!(svg(&d, false, "a&b").contains("&lt;b"));
    }
}
