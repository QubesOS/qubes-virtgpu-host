pub(crate) fn as_bytes<T>(slice: &[T]) -> &[u8] {
    // SAFETY: Any initialized byte sequence is valid for u8.
    unsafe { std::slice::from_raw_parts(slice.as_ptr().cast::<u8>(), std::mem::size_of_val(slice)) }
}

pub(crate) fn as_bytes_mut<T>(slice: &mut [T]) -> &mut [u8] {
    // SAFETY: Any initialized byte sequence is valid for u8, and the mutable
    // reference guarantees exclusive access.
    unsafe {
        std::slice::from_raw_parts_mut(
            slice.as_mut_ptr().cast::<u8>(),
            std::mem::size_of_val(slice),
        )
    }
}
