/// Implements `From` for each listed variant of a union, so that a member can be
/// passed wherever `impl Into<Union>` is accepted.
macro_rules! from_variants {
    ($union:ident { $($variant:ident($member:ty)),+ $(,)? }) => {
        $(
            impl From<$member> for $union {
                fn from(member: $member) -> Self {
                    Self::$variant(member)
                }
            }
        )+
    };
}

pub(crate) use from_variants;
