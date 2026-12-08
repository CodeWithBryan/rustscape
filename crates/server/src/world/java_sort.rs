//! JDK 11 `java.util.TimSort` with a comparator (`Arrays.sort(T[], Comparator)`,
//! `List.sort`, Kotlin's `sortedWith`), comparison for comparison.
//!
//! Content sorts with comparators that are not consistent (the werewolf
//! courses' `(a.distance - b.distance).toInt()` ranks as equal what is within
//! a tile, so it is not transitive), and their comparators read recorded
//! state (an NPC's location): which pairs are compared, in which order, and
//! where each element lands are all behaviour. This is the JDK's algorithm
//! step by step: the binary insertion sort below 32 elements, the runs, the
//! merge collapse with its fixed invariant, the merges with their galloping
//! and the adaptive `minGallop`.

/// Why a sort stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SortError<E> {
    /// The comparator failed.
    Compare(E),
    /// `IllegalArgumentException("Comparison method violates its general
    /// contract!")`, which a merge throws when an inconsistent comparator
    /// leaves a run empty.
    Contract,
}

const MIN_MERGE: usize = 32;
const MIN_GALLOP: i32 = 7;

type Cmp<'a, T, E> = &'a mut dyn FnMut(&T, &T) -> Result<i32, E>;

/// `Arrays.sort(a, c)`: sorts `a` in place.
pub fn sort<T: Clone, E>(
    a: &mut [T],
    mut compare: impl FnMut(&T, &T) -> Result<i32, E>,
) -> Result<(), SortError<E>> {
    let c: Cmp<T, E> = &mut compare;
    let hi = a.len();
    let mut lo = 0usize;
    let mut remaining = hi;
    if remaining < 2 {
        return Ok(());
    }
    if remaining < MIN_MERGE {
        let run = count_run_and_make_ascending(a, lo, hi, c)?;
        binary_sort(a, lo, hi, lo + run, c)?;
        return Ok(());
    }
    let mut ts = TimSort {
        min_gallop: MIN_GALLOP,
        run_base: Vec::new(),
        run_len: Vec::new(),
    };
    let min_run = min_run_length(remaining);
    loop {
        let mut run = count_run_and_make_ascending(a, lo, hi, c)?;
        if run < min_run {
            let force = if remaining <= min_run {
                remaining
            } else {
                min_run
            };
            binary_sort(a, lo, lo + force, lo + run, c)?;
            run = force;
        }
        ts.run_base.push(lo);
        ts.run_len.push(run);
        ts.merge_collapse(a, c)?;
        lo += run;
        remaining -= run;
        if remaining == 0 {
            break;
        }
    }
    ts.merge_force_collapse(a, c)
}

fn cmp<T, E>(c: Cmp<T, E>, x: &T, y: &T) -> Result<i32, SortError<E>> {
    c(x, y).map_err(SortError::Compare)
}

fn min_run_length(mut n: usize) -> usize {
    let mut r = 0;
    while n >= MIN_MERGE {
        r |= n & 1;
        n >>= 1;
    }
    n + r
}

fn binary_sort<T: Clone, E>(
    a: &mut [T],
    lo: usize,
    hi: usize,
    mut start: usize,
    c: Cmp<T, E>,
) -> Result<(), SortError<E>> {
    if start == lo {
        start += 1;
    }
    while start < hi {
        let pivot = a[start].clone();
        let mut left = lo;
        let mut right = start;
        while left < right {
            let mid = (left + right) >> 1;
            if cmp(c, &pivot, &a[mid])? < 0 {
                right = mid;
            } else {
                left = mid + 1;
            }
        }
        a[left..=start].rotate_right(1);
        a[left] = pivot;
        start += 1;
    }
    Ok(())
}

fn count_run_and_make_ascending<T, E>(
    a: &mut [T],
    lo: usize,
    hi: usize,
    c: Cmp<T, E>,
) -> Result<usize, SortError<E>> {
    let mut run_hi = lo + 1;
    if run_hi == hi {
        return Ok(1);
    }
    let descending = cmp(c, &a[run_hi], &a[lo])? < 0;
    run_hi += 1;
    if descending {
        while run_hi < hi && cmp(c, &a[run_hi], &a[run_hi - 1])? < 0 {
            run_hi += 1;
        }
        a[lo..run_hi].reverse();
    } else {
        while run_hi < hi && cmp(c, &a[run_hi], &a[run_hi - 1])? >= 0 {
            run_hi += 1;
        }
    }
    Ok(run_hi - lo)
}

/// `gallopLeft(key, a, base, len, hint, c)` over `a[base..base + len]`.
fn gallop_left<T, E>(
    key: &T,
    a: &[T],
    base: usize,
    len: usize,
    hint: usize,
    c: Cmp<T, E>,
) -> Result<usize, SortError<E>> {
    let (mut last_ofs, mut ofs): (i64, i64) = (0, 1);
    let len = len as i64;
    let hint = hint as i64;
    let at = |i: i64| &a[(base as i64 + i) as usize];
    if cmp(c, key, at(hint))? > 0 {
        let max_ofs = len - hint;
        while ofs < max_ofs && cmp(c, key, at(hint + ofs))? > 0 {
            last_ofs = ofs;
            ofs = (ofs << 1) + 1;
            if ofs > i32::MAX as i64 {
                ofs = max_ofs;
            }
        }
        if ofs > max_ofs {
            ofs = max_ofs;
        }
        last_ofs += hint;
        ofs += hint;
    } else {
        let max_ofs = hint + 1;
        while ofs < max_ofs && cmp(c, key, at(hint - ofs))? <= 0 {
            last_ofs = ofs;
            ofs = (ofs << 1) + 1;
            if ofs > i32::MAX as i64 {
                ofs = max_ofs;
            }
        }
        if ofs > max_ofs {
            ofs = max_ofs;
        }
        let tmp = last_ofs;
        last_ofs = hint - ofs;
        ofs = hint - tmp;
    }
    last_ofs += 1;
    while last_ofs < ofs {
        let m = last_ofs + ((ofs - last_ofs) >> 1);
        if cmp(c, key, at(m))? > 0 {
            last_ofs = m + 1;
        } else {
            ofs = m;
        }
    }
    Ok(ofs as usize)
}

/// `gallopRight(key, a, base, len, hint, c)`.
fn gallop_right<T, E>(
    key: &T,
    a: &[T],
    base: usize,
    len: usize,
    hint: usize,
    c: Cmp<T, E>,
) -> Result<usize, SortError<E>> {
    let (mut last_ofs, mut ofs): (i64, i64) = (0, 1);
    let len = len as i64;
    let hint = hint as i64;
    let at = |i: i64| &a[(base as i64 + i) as usize];
    if cmp(c, key, at(hint))? < 0 {
        let max_ofs = hint + 1;
        while ofs < max_ofs && cmp(c, key, at(hint - ofs))? < 0 {
            last_ofs = ofs;
            ofs = (ofs << 1) + 1;
            if ofs > i32::MAX as i64 {
                ofs = max_ofs;
            }
        }
        if ofs > max_ofs {
            ofs = max_ofs;
        }
        let tmp = last_ofs;
        last_ofs = hint - ofs;
        ofs = hint - tmp;
    } else {
        let max_ofs = len - hint;
        while ofs < max_ofs && cmp(c, key, at(hint + ofs))? >= 0 {
            last_ofs = ofs;
            ofs = (ofs << 1) + 1;
            if ofs > i32::MAX as i64 {
                ofs = max_ofs;
            }
        }
        if ofs > max_ofs {
            ofs = max_ofs;
        }
        last_ofs += hint;
        ofs += hint;
    }
    last_ofs += 1;
    while last_ofs < ofs {
        let m = last_ofs + ((ofs - last_ofs) >> 1);
        if cmp(c, key, at(m))? < 0 {
            ofs = m;
        } else {
            last_ofs = m + 1;
        }
    }
    Ok(ofs as usize)
}

struct TimSort {
    min_gallop: i32,
    run_base: Vec<usize>,
    run_len: Vec<usize>,
}

impl TimSort {
    fn merge_collapse<T: Clone, E>(
        &mut self,
        a: &mut [T],
        c: Cmp<T, E>,
    ) -> Result<(), SortError<E>> {
        while self.run_len.len() > 1 {
            let mut n = self.run_len.len() - 2;
            let l = &self.run_len;
            if (n > 0 && l[n - 1] <= l[n] + l[n + 1]) || (n > 1 && l[n - 2] <= l[n] + l[n - 1]) {
                if l[n - 1] < l[n + 1] {
                    n -= 1;
                }
            } else if l[n] > l[n + 1] {
                break;
            }
            self.merge_at(a, n, c)?;
        }
        Ok(())
    }

    fn merge_force_collapse<T: Clone, E>(
        &mut self,
        a: &mut [T],
        c: Cmp<T, E>,
    ) -> Result<(), SortError<E>> {
        while self.run_len.len() > 1 {
            let mut n = self.run_len.len() - 2;
            if n > 0 && self.run_len[n - 1] < self.run_len[n + 1] {
                n -= 1;
            }
            self.merge_at(a, n, c)?;
        }
        Ok(())
    }

    fn merge_at<T: Clone, E>(
        &mut self,
        a: &mut [T],
        i: usize,
        c: Cmp<T, E>,
    ) -> Result<(), SortError<E>> {
        let mut base1 = self.run_base[i];
        let mut len1 = self.run_len[i];
        let base2 = self.run_base[i + 1];
        let mut len2 = self.run_len[i + 1];
        self.run_len[i] = len1 + len2;
        self.run_base.remove(i + 1);
        self.run_len.remove(i + 1);
        let key = a[base2].clone();
        let k = gallop_right(&key, a, base1, len1, 0, c)?;
        base1 += k;
        len1 -= k;
        if len1 == 0 {
            return Ok(());
        }
        let key = a[base1 + len1 - 1].clone();
        len2 = gallop_left(&key, a, base2, len2, len2 - 1, c)?;
        if len2 == 0 {
            return Ok(());
        }
        if len1 <= len2 {
            self.merge_lo(a, base1, len1, base2, len2, c)
        } else {
            self.merge_hi(a, base1, len1, base2, len2, c)
        }
    }

    fn merge_lo<T: Clone, E>(
        &mut self,
        a: &mut [T],
        base1: usize,
        mut len1: usize,
        base2: usize,
        mut len2: usize,
        c: Cmp<T, E>,
    ) -> Result<(), SortError<E>> {
        let tmp: Vec<T> = a[base1..base1 + len1].to_vec();
        let mut cursor1 = 0usize;
        let mut cursor2 = base2;
        let mut dest = base1;
        a[dest] = a[cursor2].clone();
        dest += 1;
        cursor2 += 1;
        len2 -= 1;
        if len2 == 0 {
            a[dest..dest + len1].clone_from_slice(&tmp[cursor1..cursor1 + len1]);
            return Ok(());
        }
        if len1 == 1 {
            for k in 0..len2 {
                a[dest + k] = a[cursor2 + k].clone();
            }
            a[dest + len2] = tmp[cursor1].clone();
            return Ok(());
        }
        let mut min_gallop = self.min_gallop;
        'outer: loop {
            let mut count1 = 0i32;
            let mut count2 = 0i32;
            loop {
                if cmp(c, &a[cursor2], &tmp[cursor1])? < 0 {
                    a[dest] = a[cursor2].clone();
                    dest += 1;
                    cursor2 += 1;
                    count2 += 1;
                    count1 = 0;
                    len2 -= 1;
                    if len2 == 0 {
                        break 'outer;
                    }
                } else {
                    a[dest] = tmp[cursor1].clone();
                    dest += 1;
                    cursor1 += 1;
                    count1 += 1;
                    count2 = 0;
                    len1 -= 1;
                    if len1 == 1 {
                        break 'outer;
                    }
                }
                if (count1 | count2) >= min_gallop {
                    break;
                }
            }
            loop {
                let key = a[cursor2].clone();
                count1 = gallop_right(&key, &tmp, cursor1, len1, 0, c)? as i32;
                if count1 != 0 {
                    let n = count1 as usize;
                    a[dest..dest + n].clone_from_slice(&tmp[cursor1..cursor1 + n]);
                    dest += n;
                    cursor1 += n;
                    len1 -= n;
                    if len1 <= 1 {
                        break 'outer;
                    }
                }
                a[dest] = a[cursor2].clone();
                dest += 1;
                cursor2 += 1;
                len2 -= 1;
                if len2 == 0 {
                    break 'outer;
                }
                let key = tmp[cursor1].clone();
                count2 = gallop_left(&key, a, cursor2, len2, 0, c)? as i32;
                if count2 != 0 {
                    let n = count2 as usize;
                    for k in 0..n {
                        a[dest + k] = a[cursor2 + k].clone();
                    }
                    dest += n;
                    cursor2 += n;
                    len2 -= n;
                    if len2 == 0 {
                        break 'outer;
                    }
                }
                a[dest] = tmp[cursor1].clone();
                dest += 1;
                cursor1 += 1;
                len1 -= 1;
                if len1 == 1 {
                    break 'outer;
                }
                min_gallop -= 1;
                if !(count1 >= MIN_GALLOP || count2 >= MIN_GALLOP) {
                    break;
                }
            }
            if min_gallop < 0 {
                min_gallop = 0;
            }
            min_gallop += 2;
        }
        self.min_gallop = min_gallop.max(1);
        if len1 == 1 {
            for k in 0..len2 {
                a[dest + k] = a[cursor2 + k].clone();
            }
            a[dest + len2] = tmp[cursor1].clone();
        } else if len1 == 0 {
            return Err(SortError::Contract);
        } else {
            a[dest..dest + len1].clone_from_slice(&tmp[cursor1..cursor1 + len1]);
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn merge_hi<T: Clone, E>(
        &mut self,
        a: &mut [T],
        base1: usize,
        mut len1: usize,
        base2: usize,
        mut len2: usize,
        c: Cmp<T, E>,
    ) -> Result<(), SortError<E>> {
        let tmp: Vec<T> = a[base2..base2 + len2].to_vec();
        // Cursors as signed positions: the JDK lets them reach base - 1.
        let mut cursor1 = (base1 + len1) as i64 - 1;
        let mut cursor2 = len2 as i64 - 1;
        let mut dest = (base2 + len2) as i64 - 1;
        let u = |i: i64| i as usize;
        a[u(dest)] = a[u(cursor1)].clone();
        dest -= 1;
        cursor1 -= 1;
        len1 -= 1;
        if len1 == 0 {
            let start = u(dest - (len2 as i64 - 1));
            a[start..start + len2].clone_from_slice(&tmp[..len2]);
            return Ok(());
        }
        if len2 == 1 {
            dest -= len1 as i64;
            cursor1 -= len1 as i64;
            for k in (0..len1).rev() {
                a[u(dest + 1) + k] = a[u(cursor1 + 1) + k].clone();
            }
            a[u(dest)] = tmp[u(cursor2)].clone();
            return Ok(());
        }
        let mut min_gallop = self.min_gallop;
        'outer: loop {
            let mut count1 = 0i32;
            let mut count2 = 0i32;
            loop {
                if cmp(c, &tmp[u(cursor2)], &a[u(cursor1)])? < 0 {
                    a[u(dest)] = a[u(cursor1)].clone();
                    dest -= 1;
                    cursor1 -= 1;
                    count1 += 1;
                    count2 = 0;
                    len1 -= 1;
                    if len1 == 0 {
                        break 'outer;
                    }
                } else {
                    a[u(dest)] = tmp[u(cursor2)].clone();
                    dest -= 1;
                    cursor2 -= 1;
                    count2 += 1;
                    count1 = 0;
                    len2 -= 1;
                    if len2 == 1 {
                        break 'outer;
                    }
                }
                if (count1 | count2) >= min_gallop {
                    break;
                }
            }
            loop {
                let key = tmp[u(cursor2)].clone();
                count1 = (len1 - gallop_right(&key, a, base1, len1, len1 - 1, c)?) as i32;
                if count1 != 0 {
                    let n = count1 as i64;
                    dest -= n;
                    cursor1 -= n;
                    len1 -= count1 as usize;
                    for k in (0..count1 as usize).rev() {
                        a[u(dest + 1) + k] = a[u(cursor1 + 1) + k].clone();
                    }
                    if len1 == 0 {
                        break 'outer;
                    }
                }
                a[u(dest)] = tmp[u(cursor2)].clone();
                dest -= 1;
                cursor2 -= 1;
                len2 -= 1;
                if len2 == 1 {
                    break 'outer;
                }
                let key = a[u(cursor1)].clone();
                count2 = (len2 - gallop_left(&key, &tmp, 0, len2, len2 - 1, c)?) as i32;
                if count2 != 0 {
                    let n = count2 as i64;
                    dest -= n;
                    cursor2 -= n;
                    len2 -= count2 as usize;
                    for k in 0..count2 as usize {
                        a[u(dest + 1) + k] = tmp[u(cursor2 + 1) + k].clone();
                    }
                    if len2 <= 1 {
                        break 'outer;
                    }
                }
                a[u(dest)] = a[u(cursor1)].clone();
                dest -= 1;
                cursor1 -= 1;
                len1 -= 1;
                if len1 == 0 {
                    break 'outer;
                }
                min_gallop -= 1;
                if !(count1 >= MIN_GALLOP || count2 >= MIN_GALLOP) {
                    break;
                }
            }
            if min_gallop < 0 {
                min_gallop = 0;
            }
            min_gallop += 2;
        }
        self.min_gallop = min_gallop.max(1);
        if len2 == 1 {
            dest -= len1 as i64;
            cursor1 -= len1 as i64;
            for k in (0..len1).rev() {
                a[u(dest + 1) + k] = a[u(cursor1 + 1) + k].clone();
            }
            a[u(dest)] = tmp[u(cursor2)].clone();
        } else if len2 == 0 {
            return Err(SortError::Contract);
        } else {
            let start = u(dest - (len2 as i64 - 1));
            a[start..start + len2].clone_from_slice(&tmp[..len2]);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_like_a_stable_sort_with_a_consistent_comparator() {
        for n in [0usize, 1, 2, 5, 31, 32, 33, 64, 100, 257, 1000] {
            let mut seed = 12345u64 + n as u64;
            let values: Vec<(i32, usize)> = (0..n)
                .map(|i| {
                    seed = seed
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    (((seed >> 33) % 50) as i32, i)
                })
                .collect();
            let mut ours = values.clone();
            sort::<_, ()>(&mut ours, |a, b| Ok(a.0 - b.0)).unwrap();
            let mut std = values;
            std.sort_by_key(|v| v.0);
            assert_eq!(ours, std, "n = {n}");
        }
    }
}
