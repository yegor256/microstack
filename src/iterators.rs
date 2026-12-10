// Copyright (c) 2023 Yegor Bugayenko
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included
// in all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NON-INFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

use crate::{IntoIter, Iter, IterMut, Stack};
use std::marker::PhantomData;

impl<V: Copy, const N: usize> Iterator for IntoIter<V, N> {
    type Item = V;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.pos >= self.next {
            None
        } else {
            let v = self.items[self.pos];
            self.pos += 1;
            Some(v)
        }
    }
}

impl<V: Copy, const N: usize> IntoIterator for Stack<V, N> {
    type Item = V;
    type IntoIter = IntoIter<V, N>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        IntoIter {
            pos: 0,
            next: self.next,
            items: self.items,
        }
    }
}

impl<'a, V: Copy, const N: usize> Iterator for Iter<'a, V, N> {
    type Item = &'a V;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.pos >= self.next {
            None
        } else {
            unsafe {
                let v = self.items.add(self.pos);
                self.pos += 1;
                v.as_ref()
            }
        }
    }
}

impl<'a, V: Copy, const N: usize> Iterator for IterMut<'a, V, N> {
    type Item = &'a mut V;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.pos >= self.next {
            None
        } else {
            unsafe {
                let v = self.items.add(self.pos);
                self.pos += 1;
                v.as_mut()
            }
        }
    }
}

impl<'a, V: Copy, const N: usize> IntoIterator for &'a mut Stack<V, N> {
    type Item = &'a mut V;
    type IntoIter = IterMut<'a, V, N>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl<'a, V: Copy + 'a, const N: usize> Stack<V, N> {
    /// Iterate them.
    #[inline]
    pub const fn iter(&self) -> Iter<'_, V, N> {
        Iter {
            pos: 0,
            next: self.next,
            items: self.items.as_ptr(),
            _marker: PhantomData,
        }
    }

    /// Iterate them mutably.
    #[inline]
    pub const fn iter_mut(&mut self) -> IterMut<'_, V, N> {
        IterMut {
            pos: 0,
            next: self.next,
            items: self.items.as_mut_ptr(),
            _marker: PhantomData,
        }
    }
}

#[test]
fn push_and_iterate() {
    let mut p: Stack<u64, 16> = Stack::new();
    unsafe { p.push_unchecked(1) };
    unsafe { p.push_unchecked(2) };
    unsafe { p.push_unchecked(3) };
    let mut sum = 0;
    for x in p.iter() {
        sum += x;
    }
    assert_eq!(6, sum);
}

#[test]
fn push_and_into_iterate() {
    let mut p: Stack<u64, 16> = Stack::new();
    unsafe { p.push_unchecked(1) };
    unsafe { p.push_unchecked(2) };
    assert_eq!(vec![1, 2], p.into_iter().collect::<Vec<_>>());
}

#[test]
fn push_and_iterate_mut() {
    let mut p: Stack<u64, 16> = Stack::new();
    p.push(1);
    p.push(2);
    p.push(3);
    p.iter_mut().for_each(|x| *x *= 2);
    assert_eq!(12, p.iter().sum::<u64>());
}

#[test]
fn iterate_mut_via_for_loop() {
    let mut p: Stack<u64, 16> = Stack::new();
    p.push(2);
    p.push(4);
    for x in &mut p {
        *x += 1;
    }
    assert_eq!(vec![3, 5], p.into_iter().collect::<Vec<_>>());
}

#[test]
fn iterate_mut_empty_stack() {
    let mut p: Stack<u64, 4> = Stack::new();
    assert_eq!(None, p.iter_mut().next());
}
