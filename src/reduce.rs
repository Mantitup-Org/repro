//! A deletion-based reducer. The caller defines what counts as the same bug.

/// Try deleting large groups of items, finishing with individual items.
/// The caller must verify the starting input first. For a deterministic
/// predicate, no single remaining item can be removed while preserving it.
/// A failed experiment (e.g. a broken runner) aborts the search.
pub fn reduce<T: Clone, E>(
    best: Vec<T>,
    mut reproduces: impl FnMut(&[T]) -> Result<bool, E>,
) -> Result<Vec<T>, E> {
    reduce_batched(best, 1, |batch| Ok(reproduces(&batch[0])?.then_some(0)))
}

/// `reduce`, offering up to `width` candidates at once so they can be tried
/// side by side. `first` returns the position of the first candidate that
/// reproduces. Taking the first keeps the result the same as `reduce`'s.
pub fn reduce_batched<T: Clone, E>(
    mut best: Vec<T>,
    width: usize,
    mut first: impl FnMut(&[Vec<T>]) -> Result<Option<usize>, E>,
) -> Result<Vec<T>, E> {
    let mut chunk = best.len().div_ceil(2);
    while chunk > 0 {
        let mut start = 0;
        while start < best.len() {
            let mut batch = Vec::new();
            let mut end = start;
            while batch.len() < width.max(1) && end < best.len() {
                let next = (end + chunk).min(best.len());
                let mut trial = best.clone();
                trial.drain(end..next);
                batch.push(trial);
                end = next;
            }
            match first(&batch)? {
                Some(found) => {
                    best = batch.swap_remove(found);
                    // A later deletion can make a previously necessary item redundant.
                    start = 0;
                }
                None => start = end,
            }
        }
        chunk /= 2;
    }
    Ok(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_distant_required_items_in_order() {
        let result = reduce(vec![1, 2, 3, 4, 5], |xs| {
            Ok::<_, ()>(xs.contains(&2) && xs.contains(&5))
        });
        assert_eq!(result, Ok(vec![2, 5]));
    }

    #[test]
    fn revisits_earlier_items_after_a_deletion() {
        let result = reduce(vec![1, 2, 3], |xs| {
            Ok::<_, ()>(xs == [1, 2, 3] || xs == [1, 3] || xs == [3])
        });
        assert_eq!(result, Ok(vec![3]));
    }

    #[test]
    fn can_reduce_to_empty_or_keep_everything() {
        assert_eq!(reduce(vec![1], |_| Ok::<_, ()>(true)), Ok(vec![]));
        assert_eq!(reduce(vec![1, 2], |_| Ok::<_, ()>(false)), Ok(vec![1, 2]));
    }

    #[test]
    fn batches_give_the_same_result_as_one_at_a_time() {
        let keeps = |xs: &[u32]| {
            let sum: u32 = xs.iter().sum();
            xs.contains(&3) && xs.contains(&11) && sum.is_multiple_of(2)
        };
        let items: Vec<u32> = (1..=16).collect();
        let expected = reduce(items.clone(), |xs| Ok::<_, ()>(keeps(xs)));
        for width in 1..=5 {
            let mut asked = Vec::new();
            let found = reduce_batched(items.clone(), width, |batch| {
                asked.push(batch.len());
                Ok::<_, ()>(batch.iter().position(|xs| keeps(xs)))
            });
            assert_eq!(found, expected, "width {width}");
            assert!(asked.iter().all(|&n| n <= width));
        }
    }

    #[test]
    fn runner_errors_propagate() {
        assert_eq!(reduce(vec![1], |_| Err("no runner")), Err("no runner"));
    }
}
