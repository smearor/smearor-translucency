use crate::forward_state::ForwardState;
use crate::property::SurfaceProperty;
use glib::SignalHandlerId;
use glib::SourceId;
use glib::Variant;
use glib::WeakRef;
use glib::prelude::*;
use gtk4::gio::DBusConnection;
use smearor_translucency::SmearorTranslucency;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Debounced forwarding of `notify` on the widget to the bus. Properties
/// changed inside the settle window are accumulated and emitted as a
/// single `PropertiesChanged`. Held by [`crate::SurfaceService`];
/// [`SignalForwarding::disconnect`] detaches the handler and cancels a
/// pending emission.
#[derive(Debug)]
pub(crate) struct SignalForwarding {
    /// Widget object carrying the properties; weak to avoid a reference
    /// cycle (the service is dropped through a window handler).
    widget: WeakRef<SmearorTranslucency>,
    /// Handler of the widget's `notify` connection; `Option` so
    /// `disconnect` can take it.
    widget_handler: Option<SignalHandlerId>,
    /// Pending debounced emission; removed on disconnect so a signal cannot
    /// fire after the service (and possibly its connection) is gone.
    pending: Rc<RefCell<Option<SourceId>>>,
}

impl SignalForwarding {
    /// Connects `notify` on the widget. All covered properties are
    /// accumulated per settle window and emitted debounced (covers
    /// animations and D-Bus calls alike).
    pub(crate) fn new(connection: &DBusConnection, widget: &SmearorTranslucency) -> Self {
        let changed: Rc<RefCell<HashMap<&'static str, Variant>>> = Rc::new(RefCell::new(HashMap::new()));
        let pending: Rc<RefCell<Option<SourceId>>> = Rc::new(RefCell::new(None));
        let widget_ref = widget.downgrade();

        let forwarding = ForwardState {
            connection: connection.clone(),
            widget: widget_ref.clone(),
            pending: pending.clone(),
            changed,
        };
        let widget_handler = widget.connect_notify_local(None, move |_, pspec| {
            if let Some(property) = SurfaceProperty::from_pspec_name(pspec.name()) {
                forwarding.mark_changed(property);
            }
        });

        Self {
            widget: widget_ref,
            widget_handler: Some(widget_handler),
            pending,
        }
    }

    /// Detaches the notify handler and cancels a pending debounced
    /// emission.
    pub(crate) fn disconnect(&mut self) {
        if let Some(source_id) = self.pending.borrow_mut().take() {
            source_id.remove();
        }
        if let (Some(widget), Some(handler)) = (self.widget.upgrade(), self.widget_handler.take()) {
            widget.disconnect(handler);
        }
    }
}
