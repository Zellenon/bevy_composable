use crate::app_impl::ComponentTreeable;
use crate::tree::ComponentTree;
use bevy::prelude::Name;

pub fn name<T: Into<String>>(name: T) -> ComponentTree {
    Name::new(name.into().clone()).store()
}
