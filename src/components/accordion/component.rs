use dioxus::{logger::tracing, prelude::*};

// Generate unique IDs
use std::sync::atomic::{AtomicUsize, Ordering};

// Temporary CSS loading.
const ACCORDION_CSS: Asset = asset!("/assets/styling/accordion.css");

#[derive(Clone, Copy, PartialEq, Default)]
pub enum AccordionMode {
    #[default]
    Single,
    Multiple,
}

// #[derive(Clone, PartialEq)]
#[derive(Clone)]
struct AccordionContext {
    mode: AccordionMode,

    // Collapsible is available on single-open only.
    collapsible: bool,    

    open_items: ReadSignal<Vec<String>>,

    internal_open: Signal<Vec<String>>,

    is_controlled: bool,

    on_open_change: EventHandler<Vec<String>>,
}

#[component]
pub fn Accordion(
    #[props(default)]
    mode: AccordionMode,

    #[props(default = true)]
    collapsible: bool,

    // open is option to determine whether the component is controlled (Some) or not (None).
    // open is ReadSignal rather than signal because we want one-way data flow:
    // The parent owns the writable signal.
    // The Accordion receives read-only access.
    // The Accordion asks the parent to change the state through a callback.
    #[props(default)]
    open: Option<ReadSignal<Vec<String>>>,

    // initial state when the parent doesn't control it.
    #[props(default)]
    default_open: Vec<String>,

    // callback that reports changes.
    #[props(default)]
    on_open_change: EventHandler<Vec<String>>,

    #[props(default)]
    class: String,

    children: Element,
) -> Element {
    let internal_open = use_signal(|| default_open.clone());

    let is_controlled = open.is_some();

    // open_items observes the parent's signal (thru open prop) if controlled.
    // open_items observes internal_open if uncontrolled.
    let open_items = open.unwrap_or_else(|| internal_open.into());

    use_context_provider(|| AccordionContext {
        mode,
        collapsible,
        open_items,
        internal_open,
        is_controlled,
        on_open_change,
    });

    rsx! {
        // Temporary CSS loading.
        document::Link { rel: "stylesheet", href: ACCORDION_CSS }

        div { class: "accordion {class}", {children} }
    }
}

// Generate unique IDs
static ACCORDION_ITEM_ID: AtomicUsize = AtomicUsize::new(0);
fn next_accordion_id() -> String {
    // fetch_add(1, ...) does two things:
    // 1. Returns the current counter value.
    // 2. Increments the counter by one.
    let id = ACCORDION_ITEM_ID.fetch_add(1, Ordering::Relaxed);

    format!("accordion-item-{id}")
}


#[derive(Clone, PartialEq)]
struct AccordionItemContext {
    // value is supplied by the developer using the component.
    value: String,
    trigger_id: String,
    content_id: String,    
}

#[component]
pub fn AccordionItem(
    value: String,
    children: Element,
) -> Element {
    // we use use_hook because we need the generated ID to remain the same when an Accordion item rerenders.
    let item_id = use_hook(next_accordion_id);
    let trigger_id = format!("{item_id}-trigger");
    let content_id = format!("{item_id}-content");

    use_context_provider(|| AccordionItemContext {
        value: value.clone(),
        trigger_id,
        content_id,
    });

    rsx! {
        div { class: "accordion-item", {children} }
    }
}

#[component]
pub fn AccordionTrigger(children: Element) -> Element {
    let accordion = use_context::<AccordionContext>();
    let item = use_context::<AccordionItemContext>();

    let is_open = accordion
        .open_items
        .read()
        .contains(&item.value);

    // Accordion properties are reassigned because they are captured in the toggle closure.
    let open_items = accordion.open_items;
    let mut internal_open = accordion.internal_open;
    let is_controlled = accordion.is_controlled;
    let on_open_change = accordion.on_open_change;
    let mode = accordion.mode;

    let item_value = item.value.clone();

    let trigger_id = item.trigger_id.clone();
    let content_id = item.content_id.clone();    

    let toggle = move |_| {
        // We clone open_items because we want to calculate the next state before deciding where to store it.
        // This is particularly important for controlled components: the Accordion must not directly modify the parent's state.
        let mut next_items = open_items.read().clone();

        let existing_index = next_items
            .iter()
            .position(|value| value == &item_value);

        match mode {
            AccordionMode::Single => {
                if existing_index.is_some() {
                    if accordion.collapsible {
                        next_items.clear();
                    }
                    } else {
                        next_items.clear();
                        next_items.push(item_value.clone());
                    }
            }

            AccordionMode::Multiple => {
                if let Some(index) = existing_index {
                    next_items.remove(index);
                } else {
                    next_items.push(item_value.clone());
                }
            }
        }

        if !is_controlled {
            internal_open.set(next_items.clone());
        }

        // Notice that we call the callback in both modes - controlled and uncontrolled.
        // This is useful because an uncontrolled Accordion can still notify its parent about changes.
        on_open_change.call(next_items);        
    };

    rsx! {
        button {
            id: "{trigger_id}",
            "aria-controls": "{content_id}",
            "aria-expanded": "{is_open}",
            // When collapsible is false and an item is already open, we should communicate that it cannot be collapsed.
            "aria-disabled": is_open && mode == AccordionMode::Single && !accordion.collapsible,
            class: "accordion-trigger",
            r#type: "button",
            onclick: toggle,
            onkeydown: move |event| {
                let key = event.key();

                match key {
                    Key::ArrowDown => {
                        tracing::debug!("{key}");
                    }
                    Key::ArrowUp => {
                        tracing::debug!("{key}");

                    }
                    Key::Home => {
                        tracing::debug!("{key}");

                    }
                    Key::End => {
                        tracing::debug!("{key}");

                    }
                    _ => {}
                }
            },
            {children}
        }
    }
}

#[component]
pub fn AccordionContent(children: Element) -> Element {
    let accordion = use_context::<AccordionContext>();
    let item = use_context::<AccordionItemContext>();

    let trigger_id = item.trigger_id.clone();
    let content_id = item.content_id.clone();    

    // The Content component doesn't need to know where the state originated.
    let is_open = accordion
        .open_items
        .read()
        .contains(&item.value);

    rsx! {
        if is_open {
            div {
                id: "{content_id}",
                "aria-labelledby": "{trigger_id}",
                // hidden prop hides the content component when it is not open.
                hidden: !is_open,
                class: "accordion-content",
                {children}
            }
        }
    }
}