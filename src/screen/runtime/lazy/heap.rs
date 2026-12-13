//! A thousand rows hold the heap forty do, and a frame allocates as often
//! wherever the list is.

use super::{Core, Shelf, open, paint, press, press_to, pushed};
use crate::geometry::Point;
use crate::host::Key;
use crate::screen::runtime::touch::Hold;
use crate::testing::allocations::{allocations, live_bytes, peak_bytes};

/// The frames [`walk`] counts the allocations of, in its order.
const COUNTED: [&str; 6] = [
    "a paint at the top",
    "a key down the first page",
    "a key that scrolls, near the top",
    "a key that scrolls, half way down",
    "a paint half way down",
    "a paint at the end",
];

/// One walk down a list of `rows` by keys: painted at the top, a page and
/// more down, half way down, and at the end. Returns the most heap the walk
/// held at once, and the allocations of each frame [`COUNTED`] names.
fn walk(rows: usize) -> (isize, [usize; 6]) {
    let mut runtime = pushed(Shelf::new(rows, false));
    let mut counted = [0; 6];
    let peak = peak_bytes(|| {
        paint(&mut runtime);
        counted[0] = allocations(|| paint(&mut runtime));
        counted[1] = allocations(|| press(&mut runtime, Key::Down));
        for _ in 0..22 {
            press(&mut runtime, Key::Down);
        }
        counted[2] = allocations(|| press(&mut runtime, Key::Down));
        press_to(&mut runtime, Key::Down, rows / 2);
        counted[3] = allocations(|| press(&mut runtime, Key::Down));
        counted[4] = allocations(|| paint(&mut runtime));
        // Up from the first row wraps round to the last.
        press_to(&mut runtime, Key::Up, 0);
        press(&mut runtime, Key::Up);
        assert_eq!(runtime.focused_index(), rows - 1, "on the last row");
        counted[5] = allocations(|| paint(&mut runtime));
    });
    (peak, counted)
}

/// **A list holds the heap of the rows in sight, not of its rows**: a
/// thousand rows walked top to bottom by keys reach the peak forty do, to
/// the byte, and each frame allocates as often in either. A paint allocates
/// as often at the top, half way down and at the end, and so does a key that
/// scrolls.
#[test]
fn a_thousand_rows_hold_what_forty_do() {
    // Once unmeasured, so what the fake keeps of a frame is in place.
    walk(40);
    let (few, few_counts) = walk(40);
    let (many, many_counts) = walk(1000);
    assert_eq!(many, few, "the heap of 1,000 rows and of 40");
    assert_eq!(many_counts, few_counts, "the allocations of {COUNTED:?}");
    assert_eq!(
        many_counts[2], many_counts[3],
        "{}, {}",
        COUNTED[2], COUNTED[3]
    );
    assert_eq!(
        many_counts[0], many_counts[4],
        "{}, {}",
        COUNTED[0], COUNTED[4]
    );
    assert_eq!(
        many_counts[0], many_counts[5],
        "{}, {}",
        COUNTED[0], COUNTED[5]
    );
}

/// A paint builds the rows in sight, each once to walk it and once to draw
/// it, and the one below them to find it is not: not the rows above them.
/// After an update, every row once to measure it, and then the same.
#[test]
fn a_paint_builds_only_the_rows_in_sight() {
    let mut runtime = pushed(Shelf::new(1000, true));
    paint(&mut runtime);
    press_to(&mut runtime, Key::Down, 500);
    let in_sight = super::declared(&super::table(&runtime)).len();
    runtime.screen().built.set(0);
    paint(&mut runtime);
    let built = runtime.screen().built.get();
    assert!(
        in_sight <= 800 / super::ROW as usize + 2,
        "{in_sight} rows declared"
    );
    assert!(
        built <= 2 * in_sight + 2,
        "{built} rows built for {in_sight} in sight"
    );
    // A change of state measures every row once more, and looks for the rows
    // in sight from where they were, not from the top.
    runtime.screen().built.set(0);
    press(&mut runtime, Key::Confirm);
    let built = runtime.screen().built.get();
    assert!(
        built <= 1000 + 3 * in_sight + 4,
        "{built} rows built after an update"
    );
}

/// A swipe pages a thousand rows as it pages forty, and every swipe down the
/// thousand and back costs the same: as many allocations, and as much heap
/// at once.
#[cfg(feature = "touch")]
#[test]
fn every_swipe_costs_the_same() {
    use crate::host::SwipeDir;
    let swiped = |rows: usize, directions: &[SwipeDir]| {
        let mut runtime = pushed(Shelf::new(rows, false));
        paint(&mut runtime);
        let mut costs = std::vec::Vec::with_capacity(directions.len());
        for &direction in directions {
            let mut count = 0;
            let peak = peak_bytes(|| count = allocations(|| super::swipe(&mut runtime, direction)));
            costs.push((count, peak));
        }
        costs
    };
    use SwipeDir::{Down, Up};
    swiped(40, &[Up]);
    let few = swiped(40, &[Up]);
    let many = swiped(1000, &[Up, Up, Up, Up, Down, Down]);
    assert!(
        many.iter().all(|&cost| cost == few[0]),
        "{many:?}, and over forty rows {few:?}"
    );
}

/// **A tap's table is gone before the update.** What the update builds then
/// takes the table's room, not the room above it: on a device, where the
/// heap is first fit, a table held through an update leaves the page it
/// reads in above a hole.
#[test]
fn the_table_a_tap_routed_is_let_go_before_the_update() {
    // What each update found on the heap over what was there before its
    // table was built, and the table's own bytes.
    let update = |let_go: bool| {
        let mut runtime = open(Shelf::new(40, true));
        let core: &mut Core<'_, usize> = &mut runtime;
        let before = live_bytes();
        let mut table = core.collect();
        let table_bytes = live_bytes() - before;
        if let_go {
            core.dispatch_routed(&mut table, 3);
        } else {
            core.dispatch(3);
        }
        drop(table);
        (runtime.screen().held - before, table_bytes)
    };
    let (routed, table_bytes) = update(true);
    let (held, _) = update(false);
    assert!(table_bytes > 0, "the table is on the heap");
    assert_eq!(
        held - routed,
        table_bytes,
        "the update ran with the table's bytes given back"
    );
}

/// **So is the table of a tap that waited for its paint.** A tap that moves
/// the selection acts a frame later, from a table built again: its update
/// finds the heap as an update sent with no table at all does.
#[test]
fn a_tap_that_waited_for_its_paint_lets_its_table_go_before_the_update() {
    // What the update found on the heap over what was there before the
    // frame, and what it was sent; row 3 is stop 4, under the header.
    let update = |waited: bool| {
        let mut runtime = open(Shelf::new(40, true));
        let core: &mut Core<'_, usize> = &mut runtime;
        core.focus = 4;
        let before = live_bytes();
        if waited {
            core.hold = Some(Hold::tapped(Point::new(1, 1)));
            core.frame();
        } else {
            core.dispatch(3);
        }
        (runtime.screen().held - before, runtime.screen().opened)
    };
    assert_eq!(update(false).1, Some(3), "the row was sent");
    assert_eq!(
        update(true),
        update(false),
        "the update ran with the table given back"
    );
}
