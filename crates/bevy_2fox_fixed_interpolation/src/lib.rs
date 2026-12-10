use bevy::{
    ecs::{
        change_detection::Tick,
        component::Mutable,
        system::{ScheduleSystem, SystemChangeTick, SystemParam},
    },
    prelude::*,
};
use std::marker::PhantomData;

#[cfg(feature = "transform")]
pub mod transform;

pub mod prelude {
    pub use super::{FixedInterpolation, FixedInterpolationHelper, FixedInterpolationPlugin};

    #[cfg(feature = "transform")]
    pub use super::transform::*;
}

pub struct FixedInterpolationPlugin<T, U = ()> {
    add_ease_systems: Box<dyn Fn(&mut App) + Send + Sync>,
    _marker: PhantomData<(T, U)>,
}

impl<T, U> Plugin for FixedInterpolationPlugin<T, U>
where
    T: Component<Mutability = Mutable> + Clone + Send + Sync + 'static,
    U: Send + Sync + 'static,
{
    fn build(&self, app: &mut App) {
        app.init_resource::<LastFixedEasing<T, U>>()
            .add_systems(
                RunFixedMainLoop,
                reset_on_user_change::<T, U>.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
            )
            .add_systems(
                FixedFirst,
                (start::<T, U>, update_after_last_start_tick::<T, U>).chain(),
            )
            .add_systems(FixedLast, end::<T, U>);

        (self.add_ease_systems)(app);
    }
}

impl<T, U> FixedInterpolationPlugin<T, U>
where
    T: Send + Sync + 'static,
    U: Send + Sync + 'static,
{
    pub fn ease_with<S, M>(ease_systems: S) -> Self
    where
        S: IntoScheduleConfigs<ScheduleSystem, M> + Clone + Send + Sync + 'static,
    {
        Self {
            add_ease_systems: Box::new(move |app| {
                app.add_systems(
                    RunFixedMainLoop,
                    (ease_systems.clone(), update_after_last_easing_tick::<T, U>)
                        .chain()
                        .in_set(RunFixedMainLoopSystems::AfterFixedMainLoop),
                );
            }),
            _marker: PhantomData,
        }
    }
}

fn reset_on_user_change<T, U>(
    last_fixed_easing: Res<LastFixedEasing<T, U>>,
    query: Query<(&mut FixedInterpolation<T, U>, Ref<T>)>,
) where
    T: Component<Mutability = Mutable>,
    U: Send + Sync + 'static,
{
    for (mut interpolation, t) in query {
        let user_changed = t.is_changed_after(last_fixed_easing.after_last_easing);
        if user_changed {
            interpolation.reset();
        }
    }
}

fn start<T, U>(query: Query<(&mut FixedInterpolation<T, U>, Option<&mut T>)>)
where
    T: Component<Mutability = Mutable> + Clone,
    U: Send + Sync + 'static,
{
    for (mut interpolation, mut start) in query {
        if let Some(end) = &interpolation.end
            && let Some(start) = &mut start
        {
            **start = end.clone();
        }
        interpolation.reset();
        interpolation.start = start.as_deref().cloned();
    }
}

fn update_after_last_start_tick<T, U>(
    system_change_tick: SystemChangeTick,
    mut last_fixed_easing: ResMut<LastFixedEasing<T, U>>,
) where
    T: Send + Sync + 'static,
    U: Send + Sync + 'static,
{
    last_fixed_easing.after_last_start = system_change_tick.this_run();
}

#[allow(clippy::type_complexity)]
fn end<T, U>(
    last_fixed_easing: Res<LastFixedEasing<T, U>>,
    query: Query<(&mut FixedInterpolation<T, U>, Option<Ref<T>>)>,
) where
    T: Component<Mutability = Mutable> + Clone,
    U: Send + Sync + 'static,
{
    for (mut interpolation, end) in query {
        let user_changed = end
            .map(|e| e.is_changed_after(last_fixed_easing.after_last_start))
            .unwrap_or_default();

        if user_changed {
            interpolation.end = end.as_deref().cloned();
        } else {
            interpolation.end = None;
        }
    }
}

fn update_after_last_easing_tick<T, U>(
    system_change_tick: SystemChangeTick,
    mut last_fixed_easing: ResMut<LastFixedEasing<T, U>>,
) where
    T: Send + Sync + 'static,
    U: Send + Sync + 'static,
{
    last_fixed_easing.after_last_easing = system_change_tick.this_run();
}

#[derive(Resource)]
struct LastFixedEasing<T, U> {
    after_last_start: Tick,
    after_last_easing: Tick,
    _marker: PhantomData<(T, U)>,
}

impl<T, U> Default for LastFixedEasing<T, U> {
    fn default() -> Self {
        Self {
            after_last_start: Tick::default(),
            after_last_easing: Tick::default(),
            _marker: PhantomData,
        }
    }
}

#[derive(Component, Debug, Default, Clone)]
pub struct FixedInterpolation<T, U = ()> {
    pub start: Option<T>,
    pub end: Option<T>,
    pub data: U,
    pub disabled: bool,
}

impl<T, U> From<U> for FixedInterpolation<T, U> {
    fn from(data: U) -> Self {
        Self {
            start: None,
            end: None,
            data,
            disabled: false,
        }
    }
}

impl<T, U> FixedInterpolation<T, U> {
    pub fn reset(&mut self) {
        self.start = None;
        self.end = None;
    }

    pub fn with_start(mut self, start: T) -> Self {
        self.start = Some(start);
        self
    }

    pub fn with_end(mut self, end: T) -> Self {
        self.end = Some(end);
        self
    }

    pub fn with_start_end(mut self, start: T, end: T) -> Self {
        self.start = Some(start);
        self.end = Some(end);
        self
    }

    pub fn start_end(&self) -> Option<(&T, &T)> {
        self.start.as_ref().zip(self.end.as_ref())
    }

    pub fn start_end_mut(&mut self) -> Option<(&mut T, &mut T)> {
        self.start.as_mut().zip(self.end.as_mut())
    }

    pub fn with_data(mut self, data: U) -> Self {
        self.data = data;
        self
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(SystemParam)]
pub struct FixedInterpolationHelper<'w, 's, T, U>
where
    T: Component<Mutability = Mutable> + Send + Sync + 'static,
    U: Send + Sync + 'static,
{
    last_fixed_easing: Res<'w, LastFixedEasing<T, U>>,
    ts: Query<'w, 's, &'static mut T>,
    interpolations: Query<'w, 's, &'static mut FixedInterpolation<T, U>>,
}

impl<'w, 's, T, U> FixedInterpolationHelper<'w, 's, T, U>
where
    T: Component<Mutability = Mutable> + Send + Sync + 'static,
    U: Send + Sync + 'static,
{
    pub fn data(&self) -> &Query<'w, 's, &'static mut T> {
        &self.ts
    }

    pub fn data_mut(&mut self) -> &mut Query<'w, 's, &'static mut T> {
        &mut self.ts
    }

    pub fn interpolations(&self) -> &Query<'w, 's, &'static mut FixedInterpolation<T, U>> {
        &self.interpolations
    }

    pub fn interpolations_mut(
        &mut self,
    ) -> &mut Query<'w, 's, &'static mut FixedInterpolation<T, U>> {
        &mut self.interpolations
    }

    pub fn data_interpolations_mut(
        &mut self,
    ) -> (
        &mut Query<'w, 's, &'static mut T>,
        &mut Query<'w, 's, &'static mut FixedInterpolation<T, U>>,
    ) {
        (&mut self.ts, &mut self.interpolations)
    }

    pub fn reset(&mut self, entity: Entity) {
        if let Ok(mut interpolation) = self.interpolations.get_mut(entity) {
            if let Some(end) = interpolation.end.take()
                && let Ok(mut t) = self.ts.get_mut(entity)
            {
                let user_changed = t.is_changed_after(self.last_fixed_easing.after_last_easing);
                if !user_changed {
                    *t = end;
                }
            }
            interpolation.reset();
        }
    }

    pub fn reset_to(&mut self, entity: Entity, value: T) {
        if let Ok(mut interpolation) = self.interpolations.get_mut(entity) {
            interpolation.reset();
        }
        if let Ok(mut t) = self.ts.get_mut(entity) {
            *t = value;
        }
    }
}
