//! Moving one item of a list to a new place (plan 7.1): drag and drop, and the ‹ › and
//! ↑ ↓ buttons beside it, all use this. The item is taken out and put back in at the
//! new place, so the items between close up; a swap is the same only for neighbours.

/// Move the item at `from` to `to`. False, and nothing moved, if either is outside
/// the list or they are the same.
pub fn move_to<T>(items: &mut Vec<T>, from: usize, to: usize) -> bool {
    if from == to || from >= items.len() || to >= items.len() {
        return false;
    }
    let item = items.remove(from);
    items.insert(to, item);
    true
}

/// Where the item that was at `at` is after the item at `from` moved to `to`: so a
/// selection stays on the same item.
pub fn follow(at: usize, from: usize, to: usize) -> usize {
    if at == from {
        to
    } else if from < to && at > from && at <= to {
        at - 1
    } else if to < from && at >= to && at < from {
        at + 1
    } else {
        at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_to_last_and_back() {
        let mut v = vec!['a', 'b', 'c', 'd'];
        assert!(move_to(&mut v, 0, 3));
        assert_eq!(v, ['b', 'c', 'd', 'a']);
        assert!(move_to(&mut v, 3, 0));
        assert_eq!(v, ['a', 'b', 'c', 'd']);
    }

    #[test]
    fn same_place_or_outside_moves_nothing() {
        let mut v = vec![1, 2, 3];
        assert!(!move_to(&mut v, 1, 1));
        assert!(!move_to(&mut v, 3, 0));
        assert!(!move_to(&mut v, 0, 3));
        assert_eq!(v, [1, 2, 3]);
    }

    #[test]
    fn neighbours_swap() {
        let mut v = vec![1, 2, 3];
        assert!(move_to(&mut v, 1, 2));
        assert_eq!(v, [1, 3, 2]);
    }

    #[test]
    fn a_selection_follows_its_item() {
        // Every item, every move: the selected item is still the one selected
        for from in 0..5 {
            for to in 0..5 {
                for at in 0..5 {
                    let mut v: Vec<usize> = (0..5).collect();
                    move_to(&mut v, from, to);
                    assert_eq!(v[follow(at, from, to)], at, "from {from} to {to}, at {at}");
                }
            }
        }
    }
}
