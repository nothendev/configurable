use std::ops::RangeInclusive;

use super::*;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct Range<T> {
    pub start: T,
    pub end: T,
}

impl<T: Copy + PartialOrd> Range<T> {
    pub fn clamp(&self, value: T) -> T {
        if value < self.start {
            self.start
        } else if value > self.end {
            self.end
        } else {
            value
        }
    }
}

impl<T> From<std::ops::Range<T>> for Range<T> {
    fn from(range: std::ops::Range<T>) -> Self {
        Self {
            start: range.start,
            end: range.end,
        }
    }
}

impl<T: Copy> From<RangeInclusive<T>> for Range<T> {
    fn from(range: RangeInclusive<T>) -> Self {
        Self {
            start: *range.start(),
            end: *range.end(),
        }
    }
}

pub trait Data {
    type Default;
    type Range;

    fn construct(name: &'static str, default: Self::Default, range: Self::Range) -> Self;
}

pub struct MultiEnumData<E: NamedChoice> {
    pub default: &'static [E],
    pub name: &'static str,
}

impl<E: NamedChoice> Data for MultiEnumData<E> {
    type Default = &'static [E];
    type Range = ();

    fn construct(name: &'static str, default: &'static [E], _range: Self::Range) -> Self {
        Self { default, name }
    }
}

pub struct ConfigurableData {
    pub name: &'static str,
}

impl Data for ConfigurableData {
    type Default = ();
    type Range = ();

    fn construct(name: &'static str, _default: (), _range: Self::Range) -> Self {
        Self { name }
    }
}

pub struct PrimitiveValue<T>(pub T);
pub struct PrimitiveData<T> {
    pub name: &'static str,
    pub default: T,
}

impl<T: Copy> Data for PrimitiveData<T> {
    type Default = T;
    type Range = ();

    fn construct(name: &'static str, default: T, _range: Self::Range) -> Self {
        Self { name, default }
    }
}

pub struct StringPrimitiveData {
    pub name: &'static str,
    pub default: &'static str,
}

impl Data for StringPrimitiveData {
    type Default = &'static str;
    type Range = ();

    fn construct(name: &'static str, default: &'static str, _range: Self::Range) -> Self {
        Self { name, default }
    }
}

pub struct RangedPrimitiveData<T> {
    pub name: &'static str,
    pub default: T,
    pub range: Range<T>,
}

impl<T: Copy> Data for RangedPrimitiveData<T> {
    type Default = T;
    type Range = std::ops::Range<T>;

    fn construct(name: &'static str, default: T, range: Self::Range) -> Self {
        Self {
            name,
            default,
            range: range.into(),
        }
    }
}

impl<'a> Value for PrimitiveValue<&'a mut bool> {
    type Data = PrimitiveData<bool>;

    fn restore(&mut self, data: &Self::Data) {
        *self.0 = data.default;
    }
    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_bool(data.name, data.default, &mut self.0);
    }
}

impl<'a> Value for PrimitiveValue<&'a mut u8> {
    type Data = RangedPrimitiveData<u8>;
    fn restore(&mut self, data: &Self::Data) {
        *self.0 = data.default;
    }
    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_u8(data.name, data.default, data.range, &mut self.0);
    }
    fn fix(&mut self, data: &Self::Data) {
        *self.0 = data.range.clamp(*self.0);
    }
}

impl<'a> Value for PrimitiveValue<&'a mut u16> {
    type Data = RangedPrimitiveData<u16>;
    fn restore(&mut self, data: &Self::Data) {
        *self.0 = data.default;
    }
    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_u16(data.name, data.default, data.range, &mut self.0);
    }
    fn fix(&mut self, data: &Self::Data) {
        *self.0 = data.range.clamp(*self.0);
    }
}

impl<'a> Value for PrimitiveValue<&'a mut u32> {
    type Data = RangedPrimitiveData<u32>;
    fn restore(&mut self, data: &Self::Data) {
        *self.0 = data.default;
    }
    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_u32(data.name, data.default, data.range, &mut self.0);
    }
}

impl<'a> Value for PrimitiveValue<&'a mut u64> {
    type Data = RangedPrimitiveData<u64>;
    fn restore(&mut self, data: &Self::Data) {
        *self.0 = data.default;
    }
    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_u64(data.name, data.default, data.range, &mut self.0);
    }
    fn fix(&mut self, data: &Self::Data) {
        *self.0 = data.range.clamp(*self.0);
    }
}

impl<'a> Value for PrimitiveValue<&'a mut usize> {
    type Data = RangedPrimitiveData<usize>;
    fn restore(&mut self, data: &Self::Data) {
        *self.0 = data.default;
    }
    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_usize(data.name, data.default, data.range, &mut self.0);
    }
    fn fix(&mut self, data: &Self::Data) {
        *self.0 = data.range.clamp(*self.0);
    }
}

impl<'a> Value for PrimitiveValue<&'a mut i8> {
    type Data = RangedPrimitiveData<i8>;
    fn restore(&mut self, data: &Self::Data) {
        *self.0 = data.default;
    }
    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_i8(data.name, data.default, data.range, &mut self.0);
    }
    fn fix(&mut self, data: &Self::Data) {
        *self.0 = data.range.clamp(*self.0);
    }
}

impl<'a> Value for PrimitiveValue<&'a mut i16> {
    type Data = RangedPrimitiveData<i16>;
    fn restore(&mut self, data: &Self::Data) {
        *self.0 = data.default;
    }
    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_i16(data.name, data.default, data.range, &mut self.0);
    }
    fn fix(&mut self, data: &Self::Data) {
        *self.0 = data.range.clamp(*self.0);
    }
}

impl<'a> Value for PrimitiveValue<&'a mut i32> {
    type Data = RangedPrimitiveData<i32>;
    fn restore(&mut self, data: &Self::Data) {
        *self.0 = data.default;
    }
    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_i32(data.name, data.default, data.range, &mut self.0);
    }
    fn fix(&mut self, data: &Self::Data) {
        *self.0 = data.range.clamp(*self.0);
    }
}

impl<'a> Value for PrimitiveValue<&'a mut i64> {
    type Data = RangedPrimitiveData<i64>;
    fn restore(&mut self, data: &Self::Data) {
        *self.0 = data.default;
    }
    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_i64(data.name, data.default, data.range, &mut self.0);
    }
    fn fix(&mut self, data: &Self::Data) {
        *self.0 = data.range.clamp(*self.0);
    }
}

impl<'a> Value for PrimitiveValue<&'a mut isize> {
    type Data = RangedPrimitiveData<isize>;
    fn restore(&mut self, data: &Self::Data) {
        *self.0 = data.default;
    }
    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_isize(data.name, data.default, data.range, &mut self.0);
    }
    fn fix(&mut self, data: &Self::Data) {
        *self.0 = data.range.clamp(*self.0);
    }
}

impl<'a> Value for PrimitiveValue<&'a mut f32> {
    type Data = RangedPrimitiveData<f32>;

    fn restore(&mut self, data: &Self::Data) {
        *self.0 = data.default;
    }
    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_f32(data.name, data.default, data.range, &mut self.0);
    }
    fn fix(&mut self, data: &Self::Data) {
        *self.0 = data.range.clamp(*self.0);
    }
}

impl<'a> Value for PrimitiveValue<&'a mut f64> {
    type Data = RangedPrimitiveData<f64>;

    fn restore(&mut self, data: &Self::Data) {
        *self.0 = data.default;
    }
    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_f64(data.name, data.default, data.range, &mut self.0);
    }
    fn fix(&mut self, data: &Self::Data) {
        *self.0 = data.range.clamp(*self.0);
    }
}

impl<'a> Value for PrimitiveValue<&'a mut String> {
    type Data = StringPrimitiveData;
    fn restore(&mut self, data: &Self::Data) {
        self.0.clear();
        self.0.push_str(data.default);
    }
    fn accept_me<V: Visitor>(&mut self, data: &Self::Data, visitor: &mut V) {
        visitor.visit_string(data.name, data.default, &mut self.0);
    }
}

pub struct StringArrayData {
    pub name: &'static str,
    pub default: &'static [&'static str],
}

impl Data for StringArrayData {
    type Default = &'static [&'static str];
    type Range = ();

    fn construct(
        name: &'static str,
        default: &'static [&'static str],
        _range: Self::Range,
    ) -> Self {
        Self { name, default }
    }
}

pub trait FromDefault<T> {
    fn from_default(default: T) -> Self;
}

impl<E: NamedChoice> FromDefault<&'static [E]> for MultiEnum<E> {
    fn from_default(default: &'static [E]) -> Self {
        Self::new(default.iter().copied())
    }
}

impl FromDefault<&'static [&'static str]> for StringArray {
    fn from_default(default: &'static [&'static str]) -> Self {
        Self(default.iter().map(|s| s.to_string()).collect())
    }
}

impl<E: NamedChoice> FromDefault<E> for EnumChoice<E> {
    fn from_default(default: E) -> Self {
        Self::new(default)
    }
}
