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

use crate::Stack;
use serde::de::{Error, Expected, SeqAccess, Visitor};
use serde::ser::SerializeSeq;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt::Formatter;
use std::marker::PhantomData;

impl<V: Serialize + Copy, const N: usize> Serialize for Stack<V, N> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_seq(Some(self.next))?;
        for v in self.iter() {
            map.serialize_element(&v)?;
        }
        map.end()
    }
}

struct Vi<V, const N: usize>(PhantomData<V>);

fn length_error<E: Error>(len: usize, expected: &dyn Expected) -> E {
    len.checked_add(1).map_or_else(
        || E::custom("sequence length exceeds usize::MAX"),
        |length| E::invalid_length(length, expected),
    )
}

impl<'de, V: Copy + Deserialize<'de>, const N: usize> Visitor<'de> for Vi<V, N> {
    type Value = Stack<V, N>;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "a Stack with at most {N} elements")
    }

    fn visit_seq<A>(self, mut access: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut p: Self::Value = Stack::new();
        while let Some(v) = access.next_element()? {
            if p.len() == N {
                return Err(length_error(p.len(), &self));
            }
            p.push(v);
        }
        Ok(p)
    }
}

impl<'de, V: Copy + Deserialize<'de>, const N: usize> Deserialize<'de> for Stack<V, N> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_seq(Vi(PhantomData))
    }
}

#[cfg(test)]
use bincode::{deserialize, serialize};

#[test]
fn serialize_and_deserialize() {
    let mut before: Stack<u8, 8> = Stack::new();
    before.push(42);
    let bytes: Vec<u8> = serialize(&before).unwrap();
    let after: Stack<u8, 8> = deserialize(&bytes).unwrap();
    assert_eq!(42, after.into_iter().next().unwrap());
}

#[test]
fn rejects_stack_larger_than_capacity() {
    let mut before: Stack<u8, 4> = Stack::new();
    for v in [1, 2, 3] {
        before.push(v);
    }
    let bytes = serialize(&before).unwrap();
    let error = deserialize::<Stack<u8, 2>>(&bytes).err().unwrap();
    assert!(error.to_string().contains("invalid length 3"));
}

#[test]
fn rejects_nonempty_sequence_for_zero_capacity() {
    let bytes = serialize(&vec![1u8]).unwrap();
    let error = deserialize::<Stack<u8, 0>>(&bytes).err().unwrap();
    assert!(error.to_string().contains("invalid length 1"));
}

#[test]
fn accepts_sequence_at_exact_capacity() {
    let bytes = serialize(&vec![7u8, 8]).unwrap();
    let exact: Stack<u8, 2> = deserialize(&bytes).unwrap();
    assert_eq!(vec![7, 8], exact.into_iter().collect::<Vec<_>>());
}

#[test]
fn accepts_sequence_with_spare_capacity() {
    let bytes = serialize(&vec![7u8, 8]).unwrap();
    let spare: Stack<u8, 3> = deserialize(&bytes).unwrap();
    assert_eq!(vec![7, 8], spare.into_iter().collect::<Vec<_>>());
}

#[test]
fn accepts_empty_sequence_at_zero_capacity() {
    let empty = serialize(&Vec::<u8>::new()).unwrap();
    assert_eq!(0, deserialize::<Stack<u8, 0>>(&empty).unwrap().len());
}

#[test]
fn rejects_unrepresentable_sequence_length() {
    let visitor = Vi::<(), { usize::MAX }>(PhantomData);
    let error: serde::de::value::Error = length_error(usize::MAX, &visitor);
    assert_eq!("sequence length exceeds usize::MAX", error.to_string());
}
