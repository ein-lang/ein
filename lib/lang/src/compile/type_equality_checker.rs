use super::{error::CompileError, reference_type_resolver::ReferenceTypeResolver};
use crate::types::Type;
use std::sync::Arc;

pub struct TypeEqualityChecker {
    reference_type_resolver: Arc<ReferenceTypeResolver>,
}

impl TypeEqualityChecker {
    pub fn new(reference_type_resolver: Arc<ReferenceTypeResolver>) -> Arc<Self> {
        Self {
            reference_type_resolver,
        }
        .into()
    }

    pub fn equal(&self, one: &Type, other: &Type) -> Result<bool, CompileError> {
        let one = self.reference_type_resolver.resolve(one)?;
        let other = self.reference_type_resolver.resolve(other)?;

        let value = match (&one, &other) {
            (Type::Record(one), Type::Record(other)) => one.name() == other.name(),
            (Type::Union(one), Type::Union(other)) => {
                one.types().len() == other.types().len()
                    && one
                        .types()
                        .iter()
                        .zip(other.types())
                        .map(|(one, other)| self.equal(one, other))
                        .collect::<Result<Vec<_>, CompileError>>()?
                        .iter()
                        .all(|value| *value)
            }
            (_, _) => one == other,
        };

        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ast::*, debug::SourceInformation, types};

    #[test]
    fn equal() {
        let record_type = Type::from(types::Record::new(
            "Foo",
            vec![],
            SourceInformation::dummy(),
        ));
        let reference_type = Type::from(types::Reference::new("Foo", SourceInformation::dummy()));

        let module = Module::from_definitions_and_type_definitions(
            vec![TypeDefinition::new("Foo", record_type.clone())],
            vec![],
        );
        let reference_type_resolver = ReferenceTypeResolver::new(&module);
        let type_equality_checker = TypeEqualityChecker::new(reference_type_resolver);

        let cases: &[((Type, Type), bool)] = &[
            (
                (
                    types::Boolean::new(SourceInformation::dummy()).into(),
                    types::Boolean::new(SourceInformation::dummy()).into(),
                ),
                true,
            ),
            (
                (
                    types::Boolean::new(SourceInformation::dummy()).into(),
                    types::None::new(SourceInformation::dummy()).into(),
                ),
                false,
            ),
            ((reference_type.clone(), reference_type.clone()), true),
            ((reference_type.clone(), record_type.clone()), true),
            ((record_type.clone(), reference_type.clone()), true),
            ((record_type.clone(), record_type.clone()), true),
            (
                (
                    types::Union::new(
                        vec![
                            types::Boolean::new(SourceInformation::dummy()).into(),
                            types::None::new(SourceInformation::dummy()).into(),
                        ],
                        SourceInformation::dummy(),
                    )
                    .into(),
                    types::Union::new(
                        vec![
                            types::Boolean::new(SourceInformation::dummy()).into(),
                            types::None::new(SourceInformation::dummy()).into(),
                        ],
                        SourceInformation::dummy(),
                    )
                    .into(),
                ),
                true,
            ),
            (
                (
                    types::Union::new(
                        vec![
                            types::Boolean::new(SourceInformation::dummy()).into(),
                            types::None::new(SourceInformation::dummy()).into(),
                            types::Number::new(SourceInformation::dummy()).into(),
                        ],
                        SourceInformation::dummy(),
                    )
                    .into(),
                    types::Union::new(
                        vec![
                            types::Boolean::new(SourceInformation::dummy()).into(),
                            types::None::new(SourceInformation::dummy()).into(),
                        ],
                        SourceInformation::dummy(),
                    )
                    .into(),
                ),
                false,
            ),
            (
                (
                    types::Union::new(
                        vec![
                            types::None::new(SourceInformation::dummy()).into(),
                            record_type.clone(),
                        ],
                        SourceInformation::dummy(),
                    )
                    .into(),
                    types::Union::new(
                        vec![
                            types::None::new(SourceInformation::dummy()).into(),
                            reference_type.clone(),
                        ],
                        SourceInformation::dummy(),
                    )
                    .into(),
                ),
                true,
            ),
        ];

        for ((one, other), result) in cases {
            assert_eq!(type_equality_checker.equal(one, other), Ok(*result));
        }
    }
}
