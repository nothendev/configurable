use std::{
    collections::HashSet,
    hash::Hash,
    ops::{Deref, DerefMut},
};

#[doc(hidden)]
pub mod support;
pub use support::Range;

pub use configurable_macros::*;

#[allow(unused_variables)]
pub trait Visitor {
    fn visit_bool(&mut self, name: &'static str, default: bool, value: &mut bool) {}
    fn visit_u8(&mut self, name: &'static str, default: u8, range: Range<u8>, value: &mut u8) {}
    fn visit_u16(&mut self, name: &'static str, default: u16, range: Range<u16>, value: &mut u16) {}
    fn visit_u32(&mut self, name: &'static str, default: u32, range: Range<u32>, value: &mut u32) {}
    fn visit_u64(&mut self, name: &'static str, default: u64, range: Range<u64>, value: &mut u64) {}
    fn visit_usize(
        &mut self,
        name: &'static str,
        default: usize,
        range: Range<usize>,
        value: &mut usize,
    ) {
    }
    fn visit_i8(&mut self, name: &'static str, default: i8, range: Range<i8>, value: &mut i8) {}
    fn visit_i16(&mut self, name: &'static str, default: i16, range: Range<i16>, value: &mut i16) {}
    fn visit_i32(&mut self, name: &'static str, default: i32, range: Range<i32>, value: &mut i32) {}
    fn visit_i64(&mut self, name: &'static str, default: i64, range: Range<i64>, value: &mut i64) {}
    fn visit_isize(
        &mut self,
        name: &'static str,
        default: isize,
        range: Range<isize>,
        value: &mut isize,
    ) {
    }
    fn visit_f32(&mut self, name: &'static str, default: f32, range: Range<f32>, value: &mut f32) {}
    fn visit_f64(&mut self, name: &'static str, default: f64, range: Range<f64>, value: &mut f64) {}
    fn visit_string(&mut self, name: &'static str, default: &'static str, value: &mut String) {}
    fn visit_string_array(
        &mut self,
        name: &'static str,
        default: &'static [&'static str],
        value: &mut Vec<String>,
    ) {
    }
    fn visit_enum<'a, E: NamedChoice>(
        &mut self,
        name: &'static str,
        default: E,
        value: &mut E,
    ) {
    }
    fn visit_multi_enum<'a, E: NamedChoice>(
        &mut self,
        name: &'static str,
        default: &'static [E],
        value: &mut HashSet<E>,
    ) {
    }
    fn visit_choice_configurable<'a, C: ChoiceConfigurable>(&'a mut self, name: &'static str, default: C::Choice, value: &'a mut C) {
    }
    fn visit_configurable<'a, C: Configurable<Data = support::ConfigurableData>>(&'a mut self, name: &'static str, value: &'a mut C) {
    }
}

pub trait Value: Sized {
    type Data: 'static;

    fn restore(&mut self, data: &Self::Data);
    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V);
    fn fix(&mut self, _data: &Self::Data) {}
}

/// A collection of values.
pub trait Configurable: Value {
    // TODO: visit by reference
    // fn accept_values_ref<V: RefVisitor>(&self, data: &Self::Data, visitor: &mut V);

    /// Apply a visitor to all values contained in this configurable and to nested configurables as
    /// well.
    fn accept_values<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V);
}

pub trait ChoiceConfigurable: Configurable {
    type Choice: NamedChoice;
    #[doc(hidden)]
    type Ref<'a>: 'a where Self: 'a;
    #[doc(hidden)]
    type Mut<'a>: 'a where Self: 'a;

    fn choice(&self) -> Self::Choice;
    fn set_choice(&mut self, choice: Self::Choice);

    fn current(&self) -> Self::Ref<'_>;
    fn current_mut(&mut self) -> Self::Mut<'_>;
}

pub trait NamedChoice: Clone + Copy + Hash + PartialEq + Eq + 'static {
    fn name(&self) -> &'static str;
    fn values() -> &'static [Self];
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "rkyv-07",
    derive(rkyv07::Archive, rkyv07::Serialize, rkyv07::Deserialize)
)]
#[cfg_attr(
    feature = "rkyv-08",
    derive(rkyv08::Archive, rkyv08::Serialize, rkyv08::Deserialize)
)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MultiEnum<E: NamedChoice>(pub HashSet<E>);

impl<E: NamedChoice> MultiEnum<E> {
    pub fn new(values: impl IntoIterator<Item = E>) -> Self {
        Self(HashSet::from_iter(values))
    }

    pub fn default(values: &'static [E]) -> &'static [E] { values }
}

impl<E: NamedChoice> Deref for MultiEnum<E> {
    type Target = HashSet<E>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<E: NamedChoice> DerefMut for MultiEnum<E> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<E: NamedChoice> Value for MultiEnum<E> {
    type Data = support::MultiEnumData<E>;

    fn restore(&mut self, data: &Self::Data) {
        self.clear();
        self.extend(data.default);
    }

    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_multi_enum(data.name, data.default, &mut self.0);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "rkyv-07",
    derive(rkyv07::Archive, rkyv07::Serialize, rkyv07::Deserialize)
)]
#[cfg_attr(
    feature = "rkyv-08",
    derive(rkyv08::Archive, rkyv08::Serialize, rkyv08::Deserialize)
)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct StringArray(pub Vec<String>);

impl StringArray {
    pub fn new(values: impl IntoIterator<Item = String>) -> Self {
        Self(values.into_iter().collect())
    }

    pub fn default(values: &'static [&'static str]) -> &'static [&'static str] {
        values
    }
}

impl Deref for StringArray {
    type Target = Vec<String>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for StringArray {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Value for StringArray {
    type Data = support::StringArrayData;

    fn restore(&mut self, data: &Self::Data) {
        self.0.clear();
        self.0.extend(data.default.iter().map(|s| s.to_string()));
    }

    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_string_array(data.name, data.default, &mut self.0);
    }
}

impl From<Vec<String>> for StringArray {
    fn from(value: Vec<String>) -> Self {
        Self(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "rkyv-07",
    derive(rkyv07::Archive, rkyv07::Serialize, rkyv07::Deserialize)
)]
#[cfg_attr(
    feature = "rkyv-08",
    derive(rkyv08::Archive, rkyv08::Serialize, rkyv08::Deserialize)
)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EnumChoice<E: NamedChoice>(pub E);

impl<E: NamedChoice> EnumChoice<E> {
    pub fn new(value: E) -> Self {
        Self(value)
    }
}

impl<E: NamedChoice> Value for EnumChoice<E> {
    type Data = support::PrimitiveData<E>;

    fn restore(&mut self, data: &Self::Data) {
        self.0 = data.default;
    }

    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_enum(data.name, data.default, &mut self.0);
    }
}
