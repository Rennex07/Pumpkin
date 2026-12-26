use pumpkin_core::plugin::entity::{
    area_effect_cloud_apply::AreaEffectCloudApplyEvent, potion_splash::PotionSplashEvent,
};
use wasmtime::component::Resource;

use crate::{
    events::set_event_inner,
    pumpkin::plugin::event::{
        AreaEffectCloudApplyEvent as WitAreaEffectCloudApplyEvent, Event,
        PotionSplashEvent as WitPotionSplashEvent,
    },
    state::PluginHostState,
};

pub fn set_legacy_potion_splash(
    state: &mut PluginHostState,
    event: Resource<Event>,
    data: WitPotionSplashEvent,
) -> wasmtime::Result<Result<(), ()>> {
    let result = set_event_inner(
        state,
        &event,
        data,
        |event: &mut PotionSplashEvent, data, _| {
            event.cancelled = data.cancelled;
            Ok(())
        },
    );
    drop(event);
    result
}

pub fn set_legacy_area_effect_cloud_apply(
    state: &mut PluginHostState,
    event: Resource<Event>,
    data: WitAreaEffectCloudApplyEvent,
) -> wasmtime::Result<Result<(), ()>> {
    let result = set_event_inner(
        state,
        &event,
        data,
        |event: &mut AreaEffectCloudApplyEvent, data, _| {
            event.cancelled = data.cancelled;
            Ok(())
        },
    );
    drop(event);
    result
}
