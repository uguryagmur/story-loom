//! Roads and borders drawn by hand.

use super::*;

fn pen(n: usize) -> Ui {
    let mut h = desk();
    search(&mut h, "border");
    click(&mut h, Role::Button, &format!("Roads and borders {n}"));
    h
}
fn tap(h: &mut Ui, x: f32, y: f32) {
    mouse(h, pos2(x, y), true, Modifiers::NONE);
    mouse(h, pos2(x, y), false, Modifiers::NONE);
}
/// Where the ends of a way are on the screen.
fn ends(h: &Ui, piece: &Piece) -> [Pos2; 2] {
    let canvas = h.get_by_role(Role::Canvas).rect();
    let size = canvas.size() - vec2(44.0, 44.0);
    let width = size.x.min(size.y * 1.5);
    let paper = Rect::from_center_size(canvas.center(), vec2(width, width / 1.5));
    let at = |p: [f32; 2]| {
        let middle = paper.min + vec2(piece.pos[0], piece.pos[1]) * paper.size();
        middle + vec2(p[0], p[1]) * piece.size * width
    };
    [at(piece.way[0]), at(*piece.way.last().unwrap())]
}
fn near(a: Pos2, b: Pos2) -> bool {
    a.distance(b) < 4.0
}

#[test]
fn a_border_is_drawn_with_one_pull() {
    let mut h = pen(6);
    let (from, to) = (pos2(600.0, 300.0), pos2(900.0, 420.0));
    drag(&mut h, from, to);
    let border = only(&h);
    assert_eq!(border.drawing, "way-6");
    let [a, b] = ends(&h, &border);
    assert!(near(a, from) && near(b, to), "{a:?} {b:?}");
    assert!(border.way.len() <= 4, "a straight pull needs few points: {:?}", border.way);
    // It is taken hold of anywhere on the line, also where it has a gap.
    for part in [0.31, 0.5, 0.53, 0.56] {
        let before = only(&h);
        let at = from + (to - from) * part;
        drag(&mut h, at, at + vec2(0.0, 60.0));
        assert!(only(&h).pos[1] > before.pos[1], "{part}");
        click(&mut h, Role::Button, "Undo");
        assert_eq!(only(&h), before);
    }
    click(&mut h, Role::Button, "Undo");
    assert!(map(&h).pieces.is_empty(), "one step");
}

#[test]
fn a_road_is_clicked_point_after_point() {
    for enter in [false, true] {
        let mut h = pen(1);
        for (x, y) in [(600.0, 300.0), (700.0, 380.0), (820.0, 360.0), (900.0, 450.0)] {
            tap(&mut h, x, y);
            h.run_steps(30);
        }
        assert!(map(&h).pieces.is_empty(), "not before she says so");
        if enter {
            h.key_press(Key::Enter);
            h.run_steps(4);
        } else {
            tap(&mut h, 960.0, 480.0);
            tap(&mut h, 960.0, 480.0);
        }
        h.run_steps(6);
        let road = only(&h);
        assert_eq!(road.way.len(), if enter { 4 } else { 5 });
        assert!(near(ends(&h, &road)[0], pos2(600.0, 300.0)));
        assert!(h.query_by_label("Name of the drawing").is_none(), "the double-click only ends the line");
        click(&mut h, Role::Button, "Undo");
        assert!(map(&h).pieces.is_empty(), "one step");
    }
}

#[test]
fn escape_cancels_the_line_and_then_puts_the_pen_away() {
    let mut h = pen(1);
    tap(&mut h, 600.0, 300.0);
    h.run_steps(30);
    tap(&mut h, 700.0, 300.0);
    for _ in 0..2 {
        h.key_press(Key::Escape);
        h.run_steps(30);
    }
    drag(&mut h, pos2(600.0, 300.0), pos2(900.0, 420.0));
    assert!(map(&h).pieces.is_empty(), "the map moves again");
}

#[test]
fn a_sample_is_put_down_as_it_is() {
    let mut h = desk();
    put(&mut h, "Roads and borders 4", pos2(800.0, 380.0));
    let railway = only(&h);
    assert!(railway.way.len() > 4 && (railway.size - 0.3).abs() < 0.01);
}

#[test]
fn a_way_is_changed_like_every_drawing() {
    let mut h = pen(9);
    drag(&mut h, pos2(600.0, 300.0), pos2(900.0, 420.0));
    let first = only(&h);
    for name in ["Larger", "Turn", "Mirror"] {
        click(&mut h, Role::Button, name);
    }
    let now = only(&h);
    assert!(now.size > first.size && now.turn == 345.0 && now.flip && now.way == first.way);
}
