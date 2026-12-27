use std::{
    marker::PhantomData,
    ops::{Add, BitXor, Sub},
};

pub mod fenwick_tree;
pub mod seg_tree;

pub trait Monoid {
    type Value: Copy;
    fn identity() -> Self::Value;
    fn op(a: Self::Value, b: Self::Value) -> Self::Value;
}

pub trait Group: Monoid {
    fn inv_op(a: Self::Value, b: Self::Value) -> Self::Value;
}

pub struct Sum<T>(PhantomData<T>);
pub struct Max<T>(PhantomData<T>);
pub struct Xor<T>(PhantomData<T>);

impl<T> Monoid for Sum<T>
where
    T: Copy + Default + Add<Output = T>,
{
    type Value = T;
    fn identity() -> Self::Value {
        T::default()
    }
    fn op(a: Self::Value, b: Self::Value) -> Self::Value {
        a + b
    }
}
impl<T> Group for Sum<T>
where
    T: Copy + Default + Add<Output = T> + Sub<Output = T>,
{
    fn inv_op(a: Self::Value, b: Self::Value) -> Self::Value {
        a - b
    }
}

impl<T> Monoid for Max<T>
where
    T: Copy + Ord,
{
    type Value = Option<T>;
    fn identity() -> Self::Value {
        None
    }
    fn op(a: Self::Value, b: Self::Value) -> Self::Value {
        a.max(b)
    }
}

impl<T> Monoid for Xor<T>
where
    T: Copy + Ord + BitXor<Output = T>,
{
    type Value = u64;
    fn identity() -> Self::Value {
        0
    }
    fn op(a: Self::Value, b: Self::Value) -> Self::Value {
        a ^ b
    }
}
impl<T> Group for Xor<T>
where
    T: Copy + Ord + BitXor<Output = T>,
{
    fn inv_op(a: Self::Value, b: Self::Value) -> Self::Value {
        a ^ b
    }
}
