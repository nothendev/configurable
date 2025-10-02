use std::ops::Range;

pub trait Visitor {
    fn visit_bool(&mut self, name: &'static str, default: bool, value: &mut bool) {}
    fn visit_u8(&mut self, name: &'static str, default: u8, range: Range<u8>, value: &mut u8) {}
    fn visit_u16(&mut self, name: &'static str, default: u16, range: Range<u16>, value: &mut u16) {}
    fn visit_u32(&mut self, name: &'static str, default: u32, range: Range<u32>, value: &mut u32) {}
    fn visit_u64(&mut self, name: &'static str, default: u64, range: Range<u64>, value: &mut u64) {}
    fn visit_usize(&mut self, name: &'static str, default: usize, range: Range<usize>, value: &mut usize) {}
    fn visit_i8(&mut self, name: &'static str, default: i8, range: Range<i8>, value: &mut i8) {}
    fn visit_i16(&mut self, name: &'static str, default: i16, range: Range<i16>, value: &mut i16) {}
    fn visit_i32(&mut self, name: &'static str, default: i32, range: Range<i32>, value: &mut i32) {}
    fn visit_i64(&mut self, name: &'static str, default: i64, range: Range<i64>, value: &mut i64) {}
    fn visit_isize(&mut self, name: &'static str, default: isize, range: Range<isize>, value: &mut isize) {}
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
        default: &'static E,
        value: &mut E,
    ) {
    }
    fn visit_multi_enum<'a, E: NamedChoice>(
        &mut self,
        name: &'static str,
        default: &'static [E],
        value: &mut Vec<E>,
    ) {
    }
    fn visit_choice<'a, C: ChoiceConfigurable>(&'a mut self, name: &'static str, value: &'a mut C) {
    }
    fn visit_configurable<'a, C: Configurable>(&'a mut self, name: &'static str, value: &'a mut C) {
    }
}

pub trait Value: Sized {
    fn restore(&mut self);
    fn accept_me<V: Visitor>(&mut self, name: &'static str, visitor: &mut V);
}

/// A collection of values.
pub trait Configurable: Value {
    // TODO: visit by reference
    // fn accept_ref(&self, visitor: &mut dyn RefVisitor);

    /// Apply a visitor to all values contained in this configurable and to nested configurables as
    /// well.
    fn accept_values<V: Visitor>(&mut self, visitor: &mut V);
}

pub trait ChoiceConfigurable: Configurable {
    type Choice: NamedChoice;

    fn choice(&self) -> Self::Choice;
    fn set_choice(&mut self, choice: Self::Choice);
}

pub trait NamedChoice: Copy {
    fn name(&self) -> &'static str;
    fn values() -> &'static [Self];
}
