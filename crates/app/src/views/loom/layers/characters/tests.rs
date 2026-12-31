use super::{
    columns::{Casts, Columns, bins},
    order::{Order, tests::check},
    weave::Weave,
};
use crate::sample;
use loom_core::{Book, Counts, moment, story::Story};
use std::{rc::Rc, time::Instant};

fn story(b: &Book) -> Rc<Story> {
    Rc::new(Story::new(b, moment::Order::Reading, &mut Counts::default(), |_| true))
}

#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_weaving() {
    let b = sample::huge(5);
    let story = story(&b);
    let threads: Vec<_> = story.characters.iter().map(|c| &c.scenes[..]).collect();
    for n in [14, 150] {
        let mut times: Vec<_> = (0..15)
            .map(|_| {
                let start = Instant::now();
                let mut weave = Weave::default();
                weave.follow(&story, &threads[..n]);
                std::hint::black_box(weave);
                start.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        // Whatever else runs on the computer only makes it slower: the fastest is the true one.
        times.sort_by(f64::total_cmp);
        println!("{n} characters: fastest {:.2} ms, median {:.2} ms", times[0], times[7]);
        assert!(times[0] < 15.0, "{:.2} ms", times[0]);
    }
}

#[test]
fn after_a_change_the_rest_of_the_weave_follows() {
    fn woven(weave: &mut Weave, story: &Rc<Story>) {
        let threads: Vec<_> = story.characters.iter().take(14).map(|c| &c.scenes[..]).collect();
        weave.follow(story, &threads);
    }
    let mut b = sample::huge(1);
    let mut weave = Weave::default();
    woven(&mut weave, &story(&b));
    assert!(!weave.go_on(), "at first everything is there");
    let (scenes, who) = (b.scenes(), *b.sheets.keys().next().unwrap());
    woven(&mut weave, &story(&b));
    assert!(!weave.go_on(), "nothing has changed");
    for scene in &scenes[40..90] {
        b.node_mut(*scene).characters.insert(who);
    }
    woven(&mut weave, &story(&b));
    assert!(weave.go_on());
    while weave.go_on() {}
    let mut new = Weave::default();
    woven(&mut new, &story(&b));
    assert!(weave == new && weave.height() == new.height());
}

#[test]
fn a_large_series_is_woven_without_mistakes() {
    let b = sample::huge(1);
    let story = story(&b);
    let threads: Vec<_> = story.characters.iter().map(|c| &c.scenes[..]).collect();
    let casts = Casts::new(&threads, story.scenes.len());
    for size in [1, 8] {
        let columns = Columns::new(bins(&story, size), &casts, threads.len());
        let order = Order::new(&columns);
        check(&columns, &order);
        assert_eq!(order, Order::new(&columns), "the same story gives the same picture");
    }
}
