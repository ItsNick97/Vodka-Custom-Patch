//! Merge overlapping or touching intervals using the input allocation.

pub(crate) fn joined<T: Copy + Ord>(mut ranges: Vec<(T, T)>) -> Vec<(T, T)> {
    ranges.sort_unstable();
    let mut written = 0;
    for read in 0..ranges.len() {
        let (start, end) = ranges[read];
        if written != 0 && start <= ranges[written - 1].1 {
            let last = &mut ranges[written - 1].1;
            *last = (*last).max(end);
        } else {
            ranges[written] = (start, end);
            written += 1;
        }
    }
    ranges.truncate(written);
    ranges
}

#[cfg(test)]
mod tests {
    use super::joined;

    fn reference(mut ranges: Vec<(u64, u64)>) -> Vec<(u64, u64)> {
        ranges.sort_unstable();
        let mut out: Vec<(u64, u64)> = Vec::with_capacity(ranges.len());
        for (start, end) in ranges {
            match out.last_mut() {
                Some(last) if start <= last.1 => last.1 = last.1.max(end),
                _ => out.push((start, end)),
            }
        }
        out
    }

    #[test]
    fn joins_in_place_and_matches_reference() {
        let candidates = [(0, 0), (0, 1), (1, 3), (2, 4), (6, 8), (7, 7), (8, 9), (u64::MAX - 1, u64::MAX)];
        for mask in 0..(1usize << candidates.len()) {
            let mut input: Vec<_> = candidates.iter().enumerate().rev()
                .filter(|(i, _)| mask & (1 << i) != 0).map(|(_, p)| *p).collect();
            input.reserve(16);
            let pointer = input.as_ptr();
            let expected = reference(input.clone());
            let merged = joined(input);
            assert_eq!(merged, expected);
            assert_eq!(merged.as_ptr(), pointer);
        }
    }
}
