use std::collections::HashSet;

use crate::operations::builtins::read_methods::dict_key_order;
use crate::values::dict_value::DictKey;
use crate::values::{TypeValue, Value};

/// A `set<element>`: scalar values (those a dictionary takes as keys), each held once.
#[derive(Debug, Clone, PartialEq)]
pub struct SetValue {
    pub items: Option<HashSet<DictKey>>,
    /// The type of the elements.
    pub r#type: TypeValue,
}

impl SetValue {
    /// A set of `items`, `null` when `None`.
    pub fn new(items: Option<HashSet<DictKey>>, r#type: TypeValue) -> Self {
        Self { items, r#type }
    }

    /// The elements in a fixed order (that of the keys of a dictionary), for the loops and
    /// the texts.
    pub fn sorted(&self) -> Option<Vec<&DictKey>> {
        let mut keys: Vec<&DictKey> = self.items.as_ref()?.iter().collect();
        keys.sort_by(|a, b| dict_key_order(a, b));
        Some(keys)
    }

    /// The elements in their fixed order, as values.
    pub fn sorted_values(&self) -> Option<Vec<Value>> {
        Some(self.sorted()?.into_iter().map(DictKey::to_value).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytecodes::{BuiltinMethodBytecode as M, TypeBytecode};
    use crate::operations::builtins::methods::call_on_place;
    use crate::operations::builtins::read_methods::{call_method, eval_receiver_method};
    use crate::operations::serialize::{deserialize, serialize};
    use crate::operations::{convert, repr_value};
    use crate::results::Element;
    use crate::values::ListValue;

    fn int() -> TypeValue {
        TypeValue::new(TypeBytecode::Int, false)
    }

    fn set_type() -> TypeValue {
        TypeValue::with_contained(TypeBytecode::Set, false, vec![int()])
    }

    fn list(items: &[i64]) -> Element {
        let items = items.iter().map(|&i| Value::Integer(Some(i))).collect();
        Element::init(Value::List(Box::new(ListValue { items: Some(items), r#type: int() })))
    }

    fn set(items: &[i64]) -> Element {
        convert(&list(items), &set_type(), false).unwrap()
    }

    #[test]
    fn sets_from_lists() {
        assert_eq!(repr_value(&set(&[3, 1, 3, 2]).value), "{1, 2, 3}");
        // Only asked: a list is not a set.
        assert!(convert(&list(&[1]), &set_type(), true).is_err());
        let back = convert(&set(&[2, 1]), &TypeValue::with_contained(TypeBytecode::List, false, vec![int()]), false);
        assert_eq!(repr_value(&back.unwrap().value), "[1, 2]");
        assert_eq!(set(&[1, 2]).value, set(&[2, 1]).value);
    }

    #[test]
    fn set_methods() {
        let mut numbers = set(&[1, 2]).value;
        let two = Element::init(Value::Integer(Some(2)));
        let five = Element::init(Value::Integer(Some(5)));
        assert_eq!(call_on_place(&mut numbers, M::Add, std::slice::from_ref(&two)).unwrap().value, Value::Boolean(Some(false)));
        assert_eq!(call_on_place(&mut numbers, M::Add, std::slice::from_ref(&five)).unwrap().value, Value::Boolean(Some(true)));
        assert_eq!(call_on_place(&mut numbers, M::Remove, std::slice::from_ref(&two)).unwrap().value, Value::Boolean(Some(true)));
        let numbers = Element::init(numbers);
        assert_eq!(repr_value(&numbers.value), "{1, 5}");
        assert_eq!(call_method(&numbers, M::Contains, &[five]).unwrap().value, Value::Boolean(Some(true)));
        assert_eq!(call_method(&numbers, M::Contains, &[Element::init(Value::string("x"))]).unwrap().value, Value::Boolean(Some(false)));
        assert_eq!(eval_receiver_method(&numbers, M::Length).unwrap().value, Value::UnsignedInteger(Some(2)));
        let others = set(&[5, 7]);
        assert_eq!(repr_value(&call_method(&numbers, M::Union, std::slice::from_ref(&others)).unwrap().value), "{1, 5, 7}");
        assert_eq!(repr_value(&call_method(&numbers, M::Intersect, std::slice::from_ref(&others)).unwrap().value), "{5}");
        assert_eq!(repr_value(&call_method(&numbers, M::Except, &[list(&[1])]).unwrap().value), "{5}");
        assert_eq!(call_method(&numbers, M::IsSubsetOf, &[list(&[1, 5, 9])]).unwrap().value, Value::Boolean(Some(true)));
    }

    #[test]
    fn sets_are_serialized() {
        let numbers = set(&[4, -1]).value;
        let text = serialize(&numbers).unwrap();
        assert_eq!(text, "set<int!>{-1, 4}");
        assert_eq!(deserialize(&text).unwrap(), numbers);
    }
}
