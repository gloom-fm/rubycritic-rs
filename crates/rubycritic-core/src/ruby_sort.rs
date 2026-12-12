//! `ruby_qsort`, which Ruby's `sort` and `sort_by` call for keys that are
//! not all Floats or Integers (`flog_core::ruby_sort::sort_by_numeric_keys`
//! covers those). It is the C library's `qsort_r` when that is GNU's
//! (`HAVE_GNU_QSORT_R`). Moved here from flog-core, which no longer uses it.

use std::cmp::Ordering;

/// `ruby_qsort`, which Ruby defines as the C library's `qsort_r` on glibc.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
pub fn ruby_qsort<T, F: FnMut(&T, &T) -> Ordering>(elements: &mut [T], mut compare: F) {
    use std::ffi::{c_int, c_void};

    extern "C" {
        fn qsort_r(
            base: *mut c_void,
            count: usize,
            size: usize,
            compare: unsafe extern "C" fn(*const c_void, *const c_void, *mut c_void) -> c_int,
            argument: *mut c_void,
        );
    }

    unsafe extern "C" fn trampoline<T, F: FnMut(&T, &T) -> Ordering>(
        a: *const c_void,
        b: *const c_void,
        argument: *mut c_void,
    ) -> c_int {
        // SAFETY: qsort_r passes pointers to elements of the slice and the
        // closure given below.
        let (compare, a, b) = unsafe {
            (
                &mut *(argument as *mut F),
                &*(a as *const T),
                &*(b as *const T),
            )
        };
        compare(a, b) as c_int
    }

    // SAFETY: the pointer and length describe the slice; qsort_r only
    // moves whole elements, which are plain data here.
    unsafe {
        qsort_r(
            elements.as_mut_ptr() as *mut c_void,
            elements.len(),
            std::mem::size_of::<T>(),
            trampoline::<T, F>,
            &mut compare as *mut F as *mut c_void,
        );
    }
}

/// `ruby_qsort` on platforms without glibc: a stable sort, which gives
/// glibc's order (its `qsort_r` is a merge sort) but may not give the
/// platform's.
#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
pub fn ruby_qsort<T>(elements: &mut [T], compare: impl FnMut(&T, &T) -> Ordering) {
    elements.sort_by(compare);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `(1..40).map { |i| -(i % 3).to_f }` sorted with `sort_by` on Ruby
    /// 3.2.10 (x86_64 Linux, glibc 2.43), which called `ruby_qsort` for
    /// every key: the 1-based positions.
    #[test]
    fn keeps_the_order_of_equal_elements() {
        let mut entries: Vec<(f64, usize)> = (1..=40u32)
            .map(|i| (-f64::from(i % 3), i as usize))
            .collect();
        ruby_qsort(&mut entries, |a, b| {
            a.0.partial_cmp(&b.0).unwrap_or(Ordering::Equal)
        });
        let positions: Vec<usize> = entries.into_iter().map(|(_, position)| position).collect();
        let expected = [
            2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32, 35, 38, 1, 4, 7, 10, 13, 16, 19, 22, 25, 28,
            31, 34, 37, 40, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39,
        ];
        assert_eq!(positions, expected);
    }
}
