use pumpkin_core::plugin::api::events::entity::{AreaEffectCloudApplyEvent, PotionSplashEvent};
use wasmtime::component::Resource;

use crate::{
    events::set_event_inner,
    pumpkin::plugin::event::{
        AreaEffectCloudApplyEvent as WitAreaEffectCloudApplyEvent, Event,
        PotionSplashEvent as WitPotionSplashEvent,
    },
    state::PluginHostState,
};

// v0.2 only accepted the cancellation flag, even when the guest returned a
// different list of targets. Preserve that behavior for historical setters.
pub(crate) fn legacy_set_area_effect_cloud_apply(
    state: &mut PluginHostState,
    event: Resource<Event>,
    data: WitAreaEffectCloudApplyEvent,
) -> wasmtime::Result<Result<(), ()>> {
    set_event_inner(
        state,
        &event,
        data,
        |event: &mut AreaEffectCloudApplyEvent, data, _| {
            event.cancelled = data.cancelled;
            Ok(())
        },
    )
}

pub(crate) fn legacy_set_potion_splash(
    state: &mut PluginHostState,
    event: Resource<Event>,
    data: WitPotionSplashEvent,
) -> wasmtime::Result<Result<(), ()>> {
    set_event_inner(
        state,
        &event,
        data,
        |event: &mut PotionSplashEvent, data, _| {
            event.cancelled = data.cancelled;
            Ok(())
        },
    )
}
