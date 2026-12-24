use super::subtraction::HalfSubtract;
use crate::{
    B0, Bit, Bitstring, Or,
    bits::IfB0,
    conditionals::bitstring::{Lazy, Thunk},
};

/// [`crate::B1`] if `A < B`, otherwise [`B0`]. This is always a single bit, so it can be used
/// directly as the condition of [`IfB0`] and friends.
pub type Lt<A /*: Bitstring*/, B /*: Bitstring*/> = <A as Compare>::LessThan<B>;
/// [`crate::B1`] if `A > B`, otherwise [`B0`].
pub type Gt<A /*: Bitstring*/, B /*: Bitstring*/> = Lt<B, A>;
/// [`B0`] if `A == B` (numerically, ignoring leading zeroes), otherwise [`crate::B1`].
///
/// This is the natural form for conditionals: `IfB0<NotEqual<A, B>, Then, Else>` takes `Then`
/// exactly when the two are equal.
pub type NotEqual<A /*: Bitstring*/, B /*: Bitstring*/> = Or<Lt<A, B>, Lt<B, A>>;
/// [`crate::B1`] if `A == B` (numerically, ignoring leading zeroes), otherwise [`B0`].
pub type Equal<A /*: Bitstring*/, B /*: Bitstring*/> = <NotEqual<A, B> as Bitstring>::Not;
/// The larger of the two given bitstrings (`A` if they are equal).
pub type Max<A /*: Bitstring*/, B /*: Bitstring*/> = IfB0<Lt<A, B>, Thunk<A>, Thunk<B>>;
/// The smaller of the two given bitstrings (`A` if they are equal).
pub type Min<A /*: Bitstring*/, B /*: Bitstring*/> = IfB0<Lt<B, A>, Thunk<A>, Thunk<B>>;

/// A trait for comparing bitstrings, implemented for all bitstrings.
///
/// Comparison is computed as the final borrow of the subtraction `A - B`, using the same
/// half-subtractor circuit as [`crate::Diff`]. Unlike the bitwise gates, this treats missing
/// high bits as zeroes (because the head of a single bit is [`B0`]), so it is correct for
/// bitstrings of different widths and for untrimmed bitstrings.
pub trait Compare: Bitstring {
    /// [`crate::B1`] if `Self < Rhs`, otherwise [`B0`].
    type LessThan<Rhs: Bitstring>: Bitstring;

    /// The final borrow of `Self - Rhs - BorrowIn`. Generally, end users won't need this unless
    /// building their own arithmetic routines.
    type LessThanWithBorrow<Rhs: Bitstring, BorrowIn: Bit>: Bitstring;
}
impl<B: Bitstring> Compare for B {
    type LessThan<Rhs: Bitstring> = Self::LessThanWithBorrow<Rhs, B0>;

    type LessThanWithBorrow<Rhs: Bitstring, BorrowIn: Bit> = IfB0<
        // If *both* heads are zero, the least significant bits are the final bits to subtract
        Or<Self::Head, Rhs::Head>,
        // In that case, the borrow out of them is the borrow out of the whole subtraction
        Thunk<<Self::Lsb as HalfSubtract>::Borrow<Rhs::Lsb, BorrowIn>>,
        // Otherwise, carry the borrow into the heads
        CompareRecurse<Self, Rhs, BorrowIn>,
    >;
}

/// An internal recursion type for comparing two bitstrings. You shouldn't need to interact with
/// this as an end user.
pub struct CompareRecurse<A: Bitstring, B: Bitstring, BorrowIn: Bit> {
    _phantom: ::core::marker::PhantomData<(A, B, BorrowIn)>,
}
impl<A: Bitstring, B: Bitstring, BorrowIn: Bit> Lazy for CompareRecurse<A, B, BorrowIn> {
    type Output = <A::Head as Compare>::LessThanWithBorrow<
        B::Head,
        <A::Lsb as HalfSubtract>::Borrow<B::Lsb, BorrowIn>,
    >;
}

#[cfg(feature = "std")]
#[test]
fn compare() {
    use crate::{B1, Tape, bs};

    type T5 = bs!(1, 0, 1);
    type T6 = bs!(1, 1, 0);
    type T3 = bs!(1, 1);
    type T1 = B1;
    type T8 = bs!(1, 0, 0, 0);
    // Untrimmed 5 (0101)
    type U5 = Tape<Tape<Tape<B0, B1>, B0>, B1>;
    type T910 = bs!(1, 1, 1, 0, 0, 0, 1, 1, 1, 0);
    type T911 = bs!(1, 1, 1, 0, 0, 0, 1, 1, 1, 1);

    assert_eq!(<Lt<T5, T6> as Bitstring>::UNSIGNED, 1);
    assert_eq!(<Lt<T6, T5> as Bitstring>::UNSIGNED, 0);
    assert_eq!(<Lt<T5, T5> as Bitstring>::UNSIGNED, 0);
    assert_eq!(<Lt<T5, U5> as Bitstring>::UNSIGNED, 0);
    assert_eq!(<Lt<T1, T8> as Bitstring>::UNSIGNED, 1);
    assert_eq!(<Lt<T8, T1> as Bitstring>::UNSIGNED, 0);
    assert_eq!(<Lt<B0, B1> as Bitstring>::UNSIGNED, 1);
    assert_eq!(<Lt<B0, B0> as Bitstring>::UNSIGNED, 0);
    assert_eq!(<Lt<T910, T911> as Bitstring>::UNSIGNED, 1);

    // These are the cases that a XOR-based comparison gets wrong (3 vs 1)
    assert_eq!(<Equal<T3, T1> as Bitstring>::UNSIGNED, 0);
    assert_eq!(<NotEqual<T3, T1> as Bitstring>::UNSIGNED, 1);
    assert_eq!(<Equal<T5, U5> as Bitstring>::UNSIGNED, 1);
    assert_eq!(<NotEqual<T5, U5> as Bitstring>::UNSIGNED, 0);
    assert_eq!(<Equal<B0, B0> as Bitstring>::UNSIGNED, 1);

    assert_eq!(<Max<T5, T6> as Bitstring>::UNSIGNED, 6);
    assert_eq!(<Max<T6, T5> as Bitstring>::UNSIGNED, 6);
    assert_eq!(<Max<T1, T910> as Bitstring>::UNSIGNED, 910);
    assert_eq!(<Max<B0, T3> as Bitstring>::UNSIGNED, 3);
    assert_eq!(<Min<T5, T6> as Bitstring>::UNSIGNED, 5);
    assert_eq!(<Min<T910, T911> as Bitstring>::UNSIGNED, 910);
    assert_eq!(<Min<B0, T3> as Bitstring>::UNSIGNED, 0);

    // Post-quantum-sized values (ML-DSA-65 and ML-DSA-87 signature lengths)
    type T3309 = bs!(1, 1, 0, 0, 1, 1, 1, 0, 1, 1, 0, 1);
    type T4627 = bs!(1, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 1, 1);
    assert_eq!(T3309::UNSIGNED, 3309);
    assert_eq!(T4627::UNSIGNED, 4627);
    assert_eq!(<Max<T3309, T4627> as Bitstring>::UNSIGNED, 4627);
    assert_eq!(<Max<T4627, T3309> as Bitstring>::UNSIGNED, 4627);
    assert_eq!(<Lt<T3309, T4627> as Bitstring>::UNSIGNED, 1);
    assert_eq!(<Equal<T4627, T4627> as Bitstring>::UNSIGNED, 1);
}
