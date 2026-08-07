use std::ops::{Index, IndexMut};

#[derive(Clone, Debug)]
pub struct FixedSizeArray<T: Copy + Default, const N: usize> {
    moves: [T; N],
    len: usize,
}

impl<T: Copy + Default, const N: usize> Default for FixedSizeArray<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Copy + Default, const N: usize> FixedSizeArray<T, N> {
    #[inline]
    pub fn new() -> Self {
        FixedSizeArray {
            moves: [T::default(); N],
            len: 0,
        }
    }
    #[inline]
    pub fn from_slice(slice: &[T]) -> Self {
        let mut array = Self::new();
        let len = slice.len().min(N);
        array.moves[..len].copy_from_slice(&slice[..len]);
        array.len = len;
        array
    }
    #[inline]
    pub fn push(&mut self, elem: T) {
        debug_assert!(self.len < N, "FixedSizeArray overflow");
        self.moves[self.len] = elem;
        self.len += 1;
    }
    #[inline]
    pub fn pop(&mut self) {
        self.len = self.len.saturating_sub(1);
    }

    #[inline]
    pub fn extend<const M: usize>(&mut self, other: FixedSizeArray<T, M>) {
        debug_assert!(
            self.len + other.len <= N,
            "FixedSizeArray overflow on extend"
        );
        for i in 0..other.len {
            self.moves[self.len + i] = other.moves[i];
        }
        self.len += other.len;
    }

    #[inline]
    pub fn retain<F>(&mut self, mut f: F)
    where
        F: FnMut(&T) -> bool,
    {
        let mut i = 0;
        for j in 0..self.len {
            if f(&self.moves[j]) {
                self.moves[i] = self.moves[j];
                i += 1;
            }
        }
        self.len = i;
    }

    #[inline]
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.moves[..self.len].iter()
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline]
    pub fn sort_by<F>(&mut self, mut compare: F)
    where
        F: FnMut(&T, &T) -> std::cmp::Ordering,
    {
        self.moves[..self.len].sort_by(|a, b| compare(a, b));
    }

    #[inline]
    pub fn contains(&self, elem: &T) -> bool
    where
        T: PartialEq,
    {
        self.moves[..self.len].contains(elem)
    }
}

impl<T: Copy + Default, const N: usize> Index<usize> for FixedSizeArray<T, N> {
    type Output = T;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        &self.moves[index]
    }
}

impl<T: Copy + Default, const N: usize> IndexMut<usize> for FixedSizeArray<T, N> {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.moves[index]
    }
}
