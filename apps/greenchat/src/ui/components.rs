//! GreenChat-specific presentation components.

use gpui::{Bounds, IntoElement, Pixels, WeakEntity};
use vitral_ui::prelude::*;

use crate::application::controller::GreenChat;

pub(crate) mod avatar;
pub(crate) mod message_bubble;
pub(crate) mod pill;
pub(crate) mod status_card;

/// Wraps a trigger and stores its bounds under `id` for later flyout anchoring.
pub(crate) fn tracked_trigger(
    entity: WeakEntity<GreenChat>,
    id: &'static str,
    child: impl IntoElement,
) -> BoundsTracker {
    BoundsTracker::new(move |bounds: Bounds<Pixels>, _, cx| {
        let _ = entity.update(cx, |this, _| {
            if this.bounds_for(id) != bounds {
                this.trigger_bounds.insert(id, bounds);
            }
        });
    })
    .child(child)
}
