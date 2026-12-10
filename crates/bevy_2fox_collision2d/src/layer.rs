use bevy::prelude::*;
use bitflags::bitflags;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CollisionLayers {
    /// The layers that an entity belongs to.
    pub memberships: CollisionMask,
    /// The layers that an entity can interact with.
    pub filters: CollisionMask,
}

impl CollisionLayers {
    pub fn all_to(mask: impl Into<CollisionMask>) -> Self {
        let mask = mask.into();
        Self {
            memberships: mask,
            filters: mask,
        }
    }

    pub fn all() -> Self {
        Self::all_to(CollisionMask::all())
    }

    /// Not added or removed from the `CollisionWorld`.
    pub fn none() -> Self {
        Self::all_to(CollisionMask::empty())
    }

    pub fn memberships_only(memberships: impl Into<CollisionMask>) -> Self {
        Self::none().memberships(memberships)
    }

    pub fn filters_only(filters: impl Into<CollisionMask>) -> Self {
        Self::none().filters(filters)
    }

    pub fn memberships(mut self, memberships: impl Into<CollisionMask>) -> Self {
        self.memberships = memberships.into();
        self
    }

    pub fn filters(mut self, filters: impl Into<CollisionMask>) -> Self {
        self.filters = filters.into();
        self
    }

    pub fn is_all(self) -> bool {
        self == Self::all()
    }

    pub fn is_any(self) -> bool {
        !self.is_none()
    }

    pub fn is_none(self) -> bool {
        self == Self::none()
    }

    pub fn interacts_with(self, other: Self) -> bool {
        !(self.filters & other.memberships).is_empty()
    }
}

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct CollisionMask: u32 {
        const LAYER_1  = 1 << 0;
        const LAYER_2  = 1 << 1;
        const LAYER_3  = 1 << 2;
        const LAYER_4  = 1 << 3;
        const LAYER_5  = 1 << 4;
        const LAYER_6  = 1 << 5;
        const LAYER_7  = 1 << 6;
        const LAYER_8  = 1 << 7;
        const LAYER_9  = 1 << 8;
        const LAYER_10 = 1 << 9;
        const LAYER_11 = 1 << 10;
        const LAYER_12 = 1 << 11;
        const LAYER_13 = 1 << 12;
        const LAYER_14 = 1 << 13;
        const LAYER_15 = 1 << 14;
        const LAYER_16 = 1 << 15;
        const LAYER_17 = 1 << 16;
        const LAYER_18 = 1 << 17;
        const LAYER_19 = 1 << 18;
        const LAYER_20 = 1 << 19;
        const LAYER_21 = 1 << 20;
        const LAYER_22 = 1 << 21;
        const LAYER_23 = 1 << 22;
        const LAYER_24 = 1 << 23;
        const LAYER_25 = 1 << 24;
        const LAYER_26 = 1 << 25;
        const LAYER_27 = 1 << 26;
        const LAYER_28 = 1 << 27;
        const LAYER_29 = 1 << 28;
        const LAYER_30 = 1 << 29;
        const LAYER_31 = 1 << 30;
        const LAYER_32 = 1 << 31;
    }
}
