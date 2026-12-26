use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::tachys::html::attribute::custom::custom_attribute;
use leptos::tachys::html::event::on;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::field::FieldState;
use ndekoui_core::otp_field::{
    Normalize, OtpCommit, OtpKey, OtpKeyPress, OtpReason, OtpRules, OtpState, active_index, commit,
    completes, focus_target, hidden_input_id, key_down, normalized, normalized_with_details,
    slot_id, slot_value,
};
use web_sys::{Element, HtmlInputElement, Node};

use crate::checkable::hidden_input_style;
use crate::field::{FieldContext, control_state_of};
use crate::labelable::{Labelable, use_labelable_id};
use crate::spread::SpreadProof;

pub use ndekoui_core::otp_field::OtpValidation;

const AUTOCOMPLETE_OFF: &str = "off";
const AUTOCORRECT: &str = "autocorrect";
const ONE_TIME_CODE: &str = "one-time-code";
const PASSWORD: &str = "password";
const TEXT: &str = "text";
const NEXT: &str = "next";
const DONE: &str = "done";
const PLAIN_TEXT: &str = "text/plain";
const ANDROID: &str = "android";

#[derive(Clone, Copy)]
struct OtpContext {
    length: Signal<usize>,
    validation: Signal<OtpValidation>,
    normalize: Option<Callback<String, String>>,
    code: Memo<String>,
    held: RwSignal<String>,
    id: Signal<String>,
    autocomplete: Signal<String>,
    input_mode: Signal<Option<String>>,
    mask: Signal<bool>,
    disabled: Signal<bool>,
    read_only: Signal<bool>,
    required: Signal<bool>,
    focused: RwSignal<bool>,
    focused_index: RwSignal<usize>,
    labelled_by: Signal<Option<String>>,
    field: Option<FieldContext>,
    root: NodeRef<html::Div>,
    slots: StoredValue<Vec<Option<HtmlInputElement>>, LocalStorage>,
    next_slot: StoredValue<usize>,
    pending_focus: StoredValue<Option<(usize, String)>>,
    pending_complete: StoredValue<Option<String>>,
    on_value_change: Option<Callback<String>>,
    on_value_complete: Option<Callback<String>>,
    on_value_invalid: Option<Callback<String>>,
    auto_submit: bool,
    form: Signal<Option<String>>,
}

impl OtpContext {
    fn state(self) -> OtpState {
        let code = self.code.get();
        let length = self.length.get();
        let count = code.chars().count();
        OtpState {
            complete: count == length,
            disabled: self.disabled.get(),
            filled: !code.is_empty(),
            focused: self.focused.get(),
            read_only: self.read_only.get(),
            required: self.required.get(),
        }
    }

    fn field_state(self) -> FieldState {
        let disabled = self.disabled.get();
        control_state_of(self.field, disabled)
    }

    fn with_rules<T>(self, run: impl FnOnce(OtpRules) -> T) -> T {
        let length = self.length.get_untracked();
        let validation = self.validation.get_untracked();
        with_normalize(self.normalize, |normalize| {
            let rules = OtpRules {
                length,
                validation,
                normalize,
            };
            run(rules)
        })
    }

    fn normalized(self, text: &str) -> String {
        self.with_rules(|rules| normalized(text, rules.length, rules.validation, rules.normalize))
    }

    fn set_code(self, next: &str, reason: OtpReason) -> Option<String> {
        let normalized_code = self.normalized(next);
        let current = self.code.get_untracked();
        let length = self.length.get_untracked();
        let does_complete = completes(&normalized_code, &current, length, reason);
        let is_same = normalized_code == current;
        if is_same {
            if does_complete {
                self.complete(normalized_code);
            }
            return None;
        }
        if let Some(callback) = self.on_value_change {
            callback.run(normalized_code.clone());
        }
        self.held.set(normalized_code.clone());
        let fills = normalized_code.chars().count() == length;
        if does_complete {
            let waiting = normalized_code.clone();
            self.pending_complete.set_value(Some(waiting));
        } else if !fills {
            self.pending_complete.set_value(None);
        }
        Some(normalized_code)
    }

    fn complete(self, code: String) {
        if let Some(callback) = self.on_value_complete {
            callback.run(code);
        }
        if self.auto_submit {
            self.request_submit();
        }
    }

    fn request_submit(self) {
        let first = self.slot_at(0);
        let around = first.and_then(|input| input.form());
        let named = self.form.get_untracked().and_then(|form_id| {
            let document = document();
            let element = document.get_element_by_id(&form_id)?;
            element.dyn_into::<web_sys::HtmlFormElement>().ok()
        });
        let form = named.or(around);
        let Some(form) = form else {
            return;
        };
        let _ = form.request_submit();
    }

    fn slot_at(self, index: usize) -> Option<HtmlInputElement> {
        self.slots.with_value(|slots| {
            let slot = slots.get(index)?;
            slot.clone()
        })
    }

    fn focus_slot(self, index: usize) {
        let count = self.slots.with_value(Vec::len);
        let last = count.saturating_sub(1);
        let target = index.min(last);
        let Some(slot) = self.slot_at(target) else {
            return;
        };
        let _ = slot.focus();
        slot.select();
    }

    fn queue_focus(self, index: usize, code: String) {
        self.pending_focus.set_value(Some((index, code)));
    }

    fn follow_code(self, code: &str) {
        if let Some(field) = self.field {
            let is_dirty = field.is_dirty_value(code);
            field.set_dirty(is_dirty);
            let given = code.to_string();
            field.change(given);
        }
        let pending_focus = self.pending_focus.try_update_value(Option::take).flatten();
        if let Some((index, waited)) = pending_focus {
            let shows = waited == code;
            if shows {
                self.focus_slot(index);
            }
        }
        let pending_complete = self
            .pending_complete
            .try_update_value(Option::take)
            .flatten();
        if let Some(waited) = pending_complete {
            let shows = waited == code;
            if shows {
                self.complete(waited);
            }
        }
    }

    fn slot_focused(self, index: usize, input: &HtmlInputElement) {
        let code = self.code.get_untracked();
        let count = code.chars().count();
        let length = self.length.get_untracked();
        let moved = focus_target(index, count, length);
        if let Some(target) = moved {
            self.focus_slot(target);
            return;
        }
        self.focused_index.set(index);
        input.select();
    }

    fn slot_blurred(self, event: &ev::FocusEvent) {
        let next = event.related_target();
        let next_node = next.and_then(|target| target.dyn_into::<Node>().ok());
        let Some(root) = self.root.try_get_untracked() else {
            return;
        };
        let stays = root.is_some_and(|root| {
            let root_node: &Node = root.as_ref();
            root_node.contains(next_node.as_ref())
        });
        if stays {
            return;
        }
        self.focused.set(false);
        let Some(field) = self.field else {
            return;
        };
        field.set_touched(true);
        field.set_focused(false);
        let validates = field.validates_on_blur();
        if validates {
            let code = self.code.get_untracked();
            field.commit(code);
        }
    }

    fn take_focus(self) {
        let is_disabled = self.disabled.get_untracked();
        if is_disabled {
            return;
        }
        self.focused.set(true);
        if let Some(field) = self.field {
            field.set_focused(true);
        }
    }

    fn report_invalid(self, raw: String) {
        let Some(callback) = self.on_value_invalid else {
            return;
        };
        callback.run(raw);
    }

    fn autofilled(self, raw: String) {
        let is_disabled = self.disabled.get_untracked();
        let is_read_only = self.read_only.get_untracked();
        if is_disabled || is_read_only {
            return;
        }
        let (written, rejected) = self.with_rules(|rules| {
            normalized_with_details(&raw, rules.length, rules.validation, rules.normalize)
        });
        if rejected {
            self.report_invalid(raw);
        }
        let committed = self.set_code(&written, OtpReason::Typed);
        let Some(committed) = committed else {
            return;
        };
        let count = committed.chars().count();
        let has_code = count > 0;
        if has_code {
            let last = count - 1;
            self.queue_focus(last, committed);
        }
    }
}

#[component]
pub fn OtpField(
    length: usize,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] default_value: Option<String>,
    #[prop(into, optional)] validation_type: Signal<OtpValidation>,
    #[prop(into, optional)] normalize_value: Option<Callback<String, String>>,
    #[prop(into, optional)] input_mode: MaybeProp<String>,
    #[prop(into, optional)] autocomplete: MaybeProp<String>,
    #[prop(into, optional)] mask: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] read_only: Signal<bool>,
    #[prop(into, optional)] required: Signal<bool>,
    #[prop(into, optional)] name: MaybeProp<String>,
    #[prop(into, optional)] form: MaybeProp<String>,
    #[prop(optional)] auto_submit: bool,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    #[prop(into, optional)] on_value_complete: Option<Callback<String>>,
    #[prop(into, optional)] on_value_invalid: Option<Callback<String>>,
    #[prop(into, optional)] aria_labelledby: MaybeProp<String>,
    #[prop(into, optional)] aria_describedby: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let field = FieldContext::around();
    let labelable = Labelable::around();
    let chosen_id = use_labelable_id(id);
    let is_disabled = Signal::derive(move || {
        let field_disabled = field.is_some_and(FieldContext::is_disabled);
        let own_disabled = disabled.get();
        field_disabled || own_disabled
    });
    let starting_code = default_value.unwrap_or_default();
    let held = RwSignal::new(starting_code);
    let length_signal = Signal::stored(length);
    let raw_code = move || {
        let caller = value.get();
        caller.unwrap_or_else(|| held.get())
    };
    let normalize = normalize_value;
    let code = Memo::new(move |_| {
        let raw = raw_code();
        let validation = validation_type.get();
        with_normalize(normalize, |normalize| {
            normalized(&raw, length, validation, normalize)
        })
    });
    let caller_labelled_by = aria_labelledby;
    let labelled_by = Signal::derive(move || {
        let given = caller_labelled_by.get();
        let field_label = labelable.and_then(Labelable::label_id);
        given.or(field_label)
    });
    let input_labelled_by = Signal::derive(move || {
        let given = caller_labelled_by.get();
        let has_own = given.is_some();
        if has_own {
            return None;
        }
        labelled_by.get()
    });
    let described_by = move || {
        let own = aria_describedby.get();
        let Some(labelable) = labelable else {
            return own;
        };
        labelable.described_by(own.as_deref())
    };
    let chosen_autocomplete = Signal::derive(move || {
        let given = autocomplete.get();
        given.unwrap_or_else(|| ONE_TIME_CODE.to_string())
    });
    let chosen_input_mode = Signal::derive(move || {
        let given = input_mode.get();
        let validation = validation_type.get();
        let asked = validation.input_mode().map(String::from);
        given.or(asked)
    });
    let root = NodeRef::<html::Div>::new();
    let starting_count = code.get_untracked().chars().count();
    let starting_focus = starting_count.min(length.saturating_sub(1));
    let context = OtpContext {
        length: length_signal,
        validation: validation_type,
        normalize,
        code,
        held,
        id: chosen_id,
        autocomplete: chosen_autocomplete,
        input_mode: chosen_input_mode,
        mask,
        disabled: is_disabled,
        read_only,
        required,
        focused: RwSignal::new(false),
        focused_index: RwSignal::new(starting_focus),
        labelled_by: input_labelled_by,
        field,
        root,
        slots: StoredValue::new_local(Vec::new()),
        next_slot: StoredValue::new(0),
        pending_focus: StoredValue::new(None),
        pending_complete: StoredValue::new(None),
        on_value_change,
        on_value_complete,
        on_value_invalid,
        auto_submit,
        form: Signal::derive(move || form.get()),
    };
    let state = Signal::derive(move || context.state());
    let field_state = Signal::derive(move || context.field_state());
    let hidden_node = NodeRef::<html::Input>::new();
    if let Some(field) = field {
        join_field(field, context, hidden_node);
    }
    Effect::new(move |previous: Option<String>| {
        let current = code.get();
        let has_changed = previous.as_ref().is_some_and(|before| *before != current);
        if has_changed {
            context.follow_code(&current);
        }
        current
    });

    let has_slots = length > 0;
    let hidden_id = move || {
        let has_name = name.get().is_some();
        let control_id = chosen_id.get();
        hidden_input_id(&control_id, has_name)
    };
    let hidden_style = move || {
        let has_name = name.get().is_some();
        hidden_input_style(has_name)
    };
    let code_pattern = move || {
        let validation = validation_type.get();
        validation.code_pattern(length)
    };
    let hidden_focus = move |_: ev::FocusEvent| context.focus_slot(0);
    let hidden_input = move |event: ev::Event| {
        let is_cancelled = event.default_prevented();
        if is_cancelled {
            return;
        }
        let raw = event_target_value(&event);
        context.autofilled(raw);
        let Some(hidden) = hidden_node.get_untracked() else {
            return;
        };
        let shown = code.get_untracked();
        hidden.set_value(&shown);
    };
    let starting_hidden = code.get_untracked();
    let hidden = has_slots.then(|| {
        SpreadProof(view! {
            <input
                node_ref=hidden_node
                type=TEXT
                id=hidden_id
                form=move || form.get()
                name=move || name.get()
                value=starting_hidden
                prop:value=move || code.get()
                autocomplete=move || chosen_autocomplete.get()
                inputmode=move || chosen_input_mode.get()
                minlength=length
                maxlength=length
                pattern=code_pattern
                disabled=move || is_disabled.get()
                readonly=move || read_only.get()
                required=move || required.get()
                aria-hidden="true"
                tabindex="-1"
                style=hidden_style
                on:focus=hidden_focus
                on:input=hidden_input
            />
        })
    });
    let content = children.map(|children| {
        view! { <Provider value=context>{children()}</Provider> }
    });

    view! {
        <div
            node_ref=root
            role="group"
            aria-labelledby=move || labelled_by.get()
            aria-describedby=described_by
            data-complete=move || state.get().data_complete()
            data-disabled=move || state.get().data_disabled()
            data-filled=move || state.get().data_filled()
            data-focused=move || state.get().data_focused()
            data-readonly=move || state.get().data_readonly()
            data-required=move || state.get().data_required()
            data-touched=move || field_state.get().data_touched()
            data-dirty=move || field_state.get().data_dirty()
            data-valid=move || field_state.get().data_valid()
            data-invalid=move || field_state.get().data_invalid()
            class=move || class.get()
        >
            {content}
        </div>
        {hidden}
    }
}

#[component]
pub fn OtpFieldInput(
    #[prop(into, optional)] aria_label: MaybeProp<String>,
    #[prop(into, optional)] aria_labelledby: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let context = expect_context::<OtpContext>();
    let index = context.next_slot.get_value();
    context.next_slot.set_value(index + 1);
    let node = NodeRef::<html::Input>::new();
    let composing = StoredValue::new(None::<String>);
    let slot = Signal::derive(move || {
        let code = context.code.get();
        slot_value(&code, index)
    });
    let state = Signal::derive(move || {
        let field_state = context.state();
        let code = context.code.get();
        field_state.of_slot(&code, index)
    });
    let field_state = Signal::derive(move || context.field_state());
    let length = context.length;
    let is_first = index == 0;
    let id = move || {
        let control_id = context.id.get();
        slot_id(&control_id, index)
    };
    let autocomplete = move || {
        if is_first {
            return context.autocomplete.get();
        }
        AUTOCOMPLETE_OFF.to_string()
    };
    let input_type = move || {
        let is_masked = context.mask.get();
        if is_masked {
            return PASSWORD;
        }
        TEXT
    };
    let enter_key_hint = move || {
        let last = length.get().saturating_sub(1);
        let is_last = index == last;
        if is_last {
            return DONE;
        }
        NEXT
    };
    let max_length = move || is_first.then(|| length.get());
    let tab_index = move || {
        let is_focused = context.focused.get();
        let focused_index = context.focused_index.get();
        let count = context.code.with(|code| code.chars().count());
        let active = active_index(is_focused, focused_index, count, length.get());
        let holds_tab_stop = active == index;
        if holds_tab_stop {
            return 0;
        }
        -1
    };
    let pattern = move || {
        let validation = context.validation.get();
        validation.slot_pattern()
    };
    let own_label = move || {
        if is_first {
            return None;
        }
        aria_label.get()
    };
    let labelled_by = move || {
        let has_own_label = own_label().is_some();
        if has_own_label {
            return None;
        }
        let given = aria_labelledby.get();
        given.or_else(|| context.labelled_by.get())
    };
    let aria_invalid = move || {
        let is_disabled = context.disabled.get();
        field_state.get().aria_invalid(is_disabled)
    };
    let starting_slot = slot.get_untracked();
    Effect::new(move |_| {
        let loaded = node.get();
        let Some(loaded) = loaded else {
            return;
        };
        context
            .slots
            .update_value(|slots| place_slot(slots, index, Some(loaded)));
    });
    on_cleanup(move || {
        let _ = context
            .slots
            .try_update_value(|slots| place_slot(slots, index, None));
    });

    let show_slot = move || {
        let is_composing = composing.with_value(Option::is_some);
        if is_composing {
            return;
        }
        let Some(input) = node.get_untracked() else {
            return;
        };
        let shown = slot.get_untracked();
        let differs = input.value() != shown;
        if differs {
            input.set_value(&shown);
        }
    };
    let commit_text = move |raw: String, reason: OtpReason, input: &HtmlInputElement| {
        let is_paste = reason == OtpReason::Pasted;
        let code = context.code.get_untracked();
        let (outcome, rejected) =
            context.with_rules(|rules| commit(&raw, is_paste, &code, index, rules));
        if rejected {
            context.report_invalid(raw);
        }
        match outcome {
            OtpCommit::Keep => {}
            OtpCommit::Clear { code } => {
                let _ = context.set_code(&code, OtpReason::Cleared);
            }
            OtpCommit::Restore => {
                let shown = slot.get_untracked();
                input.set_value(&shown);
                input.select();
            }
            OtpCommit::Write { code, focus } => {
                let committed = context.set_code(&code, reason);
                if let Some(committed) = committed {
                    context.queue_focus(focus, committed);
                }
            }
        }
    };
    let mouse_down = move |event: ev::MouseEvent| {
        let is_disabled = context.disabled.get_untracked();
        if event.default_prevented() || is_disabled {
            return;
        }
        event.prevent_default();
        context.focus_slot(index);
    };
    let focus = move |event: ev::FocusEvent| {
        let is_disabled = context.disabled.get_untracked();
        if event.default_prevented() || is_disabled {
            return;
        }
        context.take_focus();
        let Some(input) = node.get_untracked() else {
            return;
        };
        context.slot_focused(index, &input);
    };
    let blur = move |event: ev::FocusEvent| {
        if event.default_prevented() {
            return;
        }
        context.slot_blurred(&event);
    };
    let composition_start = move |_: ev::CompositionEvent| {
        let is_android = runs_on_android();
        if is_android {
            return;
        }
        let current = slot.get_untracked();
        composing.set_value(Some(current));
    };
    let composition_end = move |_: ev::CompositionEvent| {
        let was_composing = composing.with_value(Option::is_some);
        if !was_composing {
            return;
        }
        composing.set_value(None);
        let is_disabled = context.disabled.get_untracked();
        let is_read_only = context.read_only.get_untracked();
        let Some(input) = node.get_untracked() else {
            return;
        };
        if !is_disabled && !is_read_only {
            let typed = input.value();
            commit_text(typed, OtpReason::Typed, &input);
        }
        show_slot();
    };
    let input = move |event: ev::Event| {
        let Some(input) = node.get_untracked() else {
            return;
        };
        let is_disabled = context.disabled.get_untracked();
        let is_read_only = context.read_only.get_untracked();
        let is_cancelled = event.default_prevented();
        let ignores = is_cancelled || is_disabled || is_read_only;
        if ignores {
            show_slot();
            return;
        }
        let is_composing = composing.with_value(Option::is_some);
        if is_composing {
            let typed = input.value();
            composing.set_value(Some(typed));
            return;
        }
        let typed = input.value();
        commit_text(typed, OtpReason::Typed, &input);
        show_slot();
    };
    let key = move |event: ev::KeyboardEvent| {
        let is_disabled = context.disabled.get_untracked();
        let is_composing = composing.with_value(Option::is_some);
        let is_cancelled = event.default_prevented();
        let ignores = is_cancelled || is_disabled || is_composing;
        if ignores {
            return;
        }
        let Some(input) = node.get_untracked() else {
            return;
        };
        let code = context.code.get_untracked();
        let selects_all = selects_all_of(&input);
        let holds_command = event.ctrl_key() || event.meta_key();
        let holds_alt = event.alt_key();
        let to_the_end = holds_command && !holds_alt;
        let key_name = event.key();
        let press = OtpKeyPress {
            key: &key_name,
            to_the_end,
            rtl: is_right_to_left(&input),
            index,
            length: length.get_untracked(),
            code: &code,
            selects_all,
            read_only: context.read_only.get_untracked(),
        };
        let action = key_down(press);
        match action {
            OtpKey::Ignore => {}
            OtpKey::Stop => stop(&event),
            OtpKey::Focus(target) => {
                stop(&event);
                context.focus_slot(target);
            }
            OtpKey::Edit { code, focus } => {
                stop(&event);
                let committed = context.set_code(&code, OtpReason::Key);
                if let Some(committed) = committed {
                    context.queue_focus(focus, committed);
                }
            }
        }
    };
    let paste = move |event: ev::ClipboardEvent| {
        let is_disabled = context.disabled.get_untracked();
        let is_read_only = context.read_only.get_untracked();
        let is_cancelled = event.default_prevented();
        let ignores = is_cancelled || is_disabled || is_read_only;
        if ignores {
            return;
        }
        let data = event.clipboard_data();
        let pasted = data.and_then(|data| data.get_data(PLAIN_TEXT).ok());
        let Some(pasted) = pasted else {
            return;
        };
        event.prevent_default();
        let Some(input) = node.get_untracked() else {
            return;
        };
        commit_text(pasted, OtpReason::Pasted, &input);
    };

    let state_attributes = (
        custom_attribute("data-length", move || length.get()),
        custom_attribute("data-complete", move || state.get().data_complete()),
        custom_attribute("data-disabled", move || state.get().data_disabled()),
        custom_attribute("data-filled", move || state.get().data_filled()),
        custom_attribute("data-focused", move || state.get().data_focused()),
        custom_attribute("data-readonly", move || state.get().data_readonly()),
        custom_attribute("data-required", move || state.get().data_required()),
        custom_attribute("data-touched", move || field_state.get().data_touched()),
        custom_attribute("data-dirty", move || field_state.get().data_dirty()),
        custom_attribute("data-valid", move || field_state.get().data_valid()),
        custom_attribute("data-invalid", move || field_state.get().data_invalid()),
    );
    let events = (
        on(ev::mousedown, mouse_down),
        on(ev::focus, focus),
        on(ev::blur, blur),
        on(ev::compositionstart, composition_start),
        on(ev::compositionend, composition_end),
        on(ev::input, input),
        on(ev::keydown, key),
        on(ev::paste, paste),
    );

    view! {
        <input
            {..custom_attribute(AUTOCORRECT, AUTOCOMPLETE_OFF)}
            node_ref=node
            id=id
            type=input_type
            inputmode=move || context.input_mode.get()
            autocomplete=autocomplete
            spellcheck="false"
            enterkeyhint=enter_key_hint
            maxlength=max_length
            tabindex=tab_index
            disabled=move || context.disabled.get()
            form=move || context.form.get()
            pattern=pattern
            readonly=move || context.read_only.get()
            required=move || context.required.get()
            aria-label=own_label
            aria-labelledby=labelled_by
            aria-invalid=aria_invalid
            value=starting_slot
            prop:value=move || slot.get()
            {..state_attributes}
            {..events}
            class=move || class.get()
        />
    }
}

fn join_field(field: FieldContext, context: OtpContext, hidden: NodeRef<html::Input>) {
    Effect::new(move |_| {
        let code = context.code.get();
        let is_filled = !code.is_empty();
        field.set_filled(is_filled);
    });
    Effect::new(move |_| {
        let loaded = hidden.get();
        let Some(loaded) = loaded else {
            return;
        };
        field.register_control(loaded);
    });
    on_cleanup(move || field.forget_control());
}

fn with_normalize<T>(
    normalize: Option<Callback<String, String>>,
    run: impl FnOnce(Normalize) -> T,
) -> T {
    let Some(normalize) = normalize else {
        return run(None);
    };
    let cleaned = move |text: &str| -> String {
        let given = text.to_string();
        normalize.run(given)
    };
    run(Some(&cleaned))
}

fn place_slot(
    slots: &mut Vec<Option<HtmlInputElement>>,
    index: usize,
    slot: Option<HtmlInputElement>,
) {
    let needed = index + 1;
    let is_short = slots.len() < needed;
    if is_short {
        slots.resize(needed, None);
    }
    slots[index] = slot;
}

fn selects_all_of(input: &HtmlInputElement) -> bool {
    let text_length = input.value().encode_utf16().count();
    let start = input.selection_start().ok().flatten();
    let end = input.selection_end().ok().flatten();
    let starts_at_zero = start == Some(0);
    let ends_at_length = end.is_some_and(|end| end as usize == text_length);
    starts_at_zero && ends_at_length
}

fn is_right_to_left(input: &HtmlInputElement) -> bool {
    let element: &Element = input.as_ref();
    let found = element.closest("[dir]").ok().flatten();
    let direction = found.and_then(|found| found.get_attribute("dir"));
    direction.as_deref() == Some("rtl")
}

fn stop(event: &ev::KeyboardEvent) {
    event.prevent_default();
    event.stop_propagation();
}

fn runs_on_android() -> bool {
    let agent = window().navigator().user_agent();
    let agent = agent.unwrap_or_default();
    let lowered = agent.to_lowercase();
    lowered.contains(ANDROID)
}
