use bevy::prelude::*;
use std::slice;

pub mod prelude {
    pub use super::{LinkedBy, LinksTo};
}

#[derive(Component, FromTemplate, Deref, Debug, Clone, Copy, PartialEq, Eq)]
#[relationship(relationship_target = LinkedBy)]
pub struct LinksTo(Entity);

#[derive(Component, Deref, Default, Debug, PartialEq, Eq)]
#[relationship_target(relationship = LinksTo, linked_spawn)]
pub struct LinkedBy(Vec<Entity>);

impl<'a> IntoIterator for &'a LinkedBy {
    type Item = <Self::IntoIter as Iterator>::Item;

    type IntoIter = slice::Iter<'a, Entity>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
