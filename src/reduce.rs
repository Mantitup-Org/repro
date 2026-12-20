//! A deletion-based reducer. The caller defines what counts as the same bug.

/// Try deleting large groups of items, finishing with individual items.
/// The caller must verify the starting input first. For a deterministic
/// predicate, no single remaining item can be removed while preserving it.
/// A failed experiment (e.g. a broken runner) aborts the search.
pub fn reduce<T: Clone, E>(
    mut best: Vec<T>,
    mut reproduces: impl FnMut(&[T]) -> Result<bool, E>,
) -> Result<Vec<T>, E> {
    let mut chunk = best.len().div_ceil(2);
    while chunk > 0 {
        let mut start = 0;
        while start < best.len() {
            let end = (start + chunk).min(best.len());
            let mut trial = best.clone();
            trial.drain(start..end);
            if reproduces(&trial)? {
                best = trial;
                // A later deletion can make a previously necessary item redundant.
                start = 0;
            } else {
                start = end;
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
    fn runner_errors_propagate() {
        assert_eq!(reduce(vec![1], |_| Err("no runner")), Err("no runner"));
    }
}
