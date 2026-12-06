// The mapping table of the translator: every ndekoui module a translated
// file may import, with what each of its exports becomes in Rust.
//
// A file whose imports are all in this table (plus React's `useState` and
// `useId`) can be translated. Every other import makes the translator skip
// the file with the reason `needs <module>`, so `run.mjs --report` counts,
// for each missing module, the files it would unlock.
//
// When another lane merges a primitive, add its row here: the module
// specifier ndekoui imports, the registry item, the Rust module path (the
// same in both flavours, under `crate::components::`), and its exports.
//
// An export is one of:
//   - `component`: a component drawn in JSX. `props` maps each React prop to
//     its Rust form; a prop missing from `props` is refused, unless it is an
//     attribute the component passes on to its element (`attributes`).
//   - `const`: a class string or another constant, used by name, with its
//     Rust type: `str` for a `&str` constant.
//   - `function`: a helper called with the same arguments.
//
// A prop is one of:
//   - `{ kind: 'enum', rust, enum, values }`: a string union, as the enum
//     `enum` with one variant per value (`'icon-sm'` is `ButtonSize::IconSm`).
//   - `{ kind: 'string', rust }`: a text; `rust` is the Rust prop name.
//   - `{ kind: 'bool', rust }`, `{ kind: 'number', rust, number }`: `number`
//     is the Rust type the prop takes (`f64` or `i32`).
//   - `{ kind: 'event', leptos, dioxus, event }`: a handler prop, named per
//     flavour, with the React event it receives (`MouseEvent`).
//   - `{ kind: 'drop' }`: a prop with no Rust form that changes nothing
//     drawn, such as `nativeButton` next to `href`.
//   - `{ kind: 'selected-options' }`: a native select's `defaultValue`, a
//     text or an array of texts: each `<option>` child whose value matches
//     gets `selected`, as React's server markup does.
//   - `{ kind: 'render-button', rust }`: `render={<Button variant=… />}` on
//     a trigger that takes a button's look as its `rust` class prop:
//     `button_variants(variant, size)`, merged with the Button's className;
//     its aria and data attributes go to the part. Optional `buttonProps`
//     maps a Button's bool prop to the part's (`disabled` to
//     `button_disabled`), and `plain` names the bool prop the part takes to
//     draw a bare `<button type='button'>` render.
//   - `{ kind: 'render-link' }`: `render={<a href=… />}`, which becomes the
//     component's `href` prop.
//   - `{ kind: 'render-tag', rust, enum, tags }`: `render={<div />}` on a
//     part that takes the element it draws as the enum `enum`; `tags` maps
//     each tag to its variant.
//   - `{ kind: 'render-element', classes, variant, defaultVariant, slot }`:
//     `render={<a … />}`
//     on a part whose Rust form draws one element: the translator draws the
//     render element itself, with the part's `data-slot` and its classes,
//     `cn(classes(variant), className)`, as Base UI's `useRender` does.
//     `classes` is the part's class function, `variant` its enum prop and
//     `defaultVariant` the enum's default value.
//   - `{ kind: 'node-ref' }`: `ref={inputRef}`, a `useRef` the file only
//     focuses: Leptos's `node_ref`, Dioxus's `onmounted` keeping the element.
//   - `{ kind: 'view', rust }`: a prop that takes something to draw, such
//     as an orb's `glyph={<MailIcon strokeWidth={2.25} />}`: one icon that
//     reads no state, given as `|| view! { … }` to Leptos and as
//     `rsx! { … }` to Dioxus.
//
// `attributes` says how the component passes other attributes on:
//   - `leptos: 'attr'`: Leptos takes them as `attr:<name>`;
//   - `dioxus: 'global'`: Dioxus takes the global attributes
//     (`extends = GlobalAttributes`), and `dioxusExtra` names the element
//     attributes it also takes (`extends = textarea`).
// `children` is false for a component that takes none. `childrenFn: true`
// marks a Leptos part that calls its children more than once (`ChildrenFn`),
// so an owned text drawn inside it is copied each time.
// `context: true` marks a part that gives its children a context (Leptos's
// `provide_context`): what its children draw is made inside it, lazily.
//
// Each Rust path is relative to `crate::components::`; icons, `cn` and
// `use_id` come from the flavour crate (`ndekoui_leptos`, `ndekoui_dioxus`).

/** The variants of `Button`, as `ButtonVariant`. */
const BUTTON_VARIANTS = {
  default: 'Default',
  destructive: 'Destructive',
  outline: 'Outline',
  secondary: 'Secondary',
  ghost: 'Ghost',
  link: 'Link',
};

/** The sizes of `Button`, as `ButtonSize`. */
const BUTTON_SIZES = {
  sm: 'Sm',
  default: 'Default',
  lg: 'Lg',
  'icon-sm': 'IconSm',
  icon: 'Icon',
  'icon-lg': 'IconLg',
};

const BADGE_VARIANTS = {
  default: 'Default',
  secondary: 'Secondary',
  outline: 'Outline',
  success: 'Success',
  warning: 'Warning',
  info: 'Info',
  destructive: 'Destructive',
};

const CONTROL_SIZES = { sm: 'Sm', default: 'Default', lg: 'Lg' };

/** The tones of `StatusOrb`, as `StatusOrbTone`. */
const STATUS_ORB_TONES = {
  success: 'Success',
  error: 'Error',
  warning: 'Warning',
  info: 'Info',
  loading: 'Loading',
  neutral: 'Neutral',
  brand: 'Brand',
};

/** The sizes of `StatusOrb`, as `StatusOrbSize`. */
const STATUS_ORB_SIZES = { md: 'Md', sm: 'Sm' };

const CLASS = { kind: 'string', rust: 'class' };

/** The variants of `Toggle`, as `ToggleVariant`, which `ui::toggle`
 * exports for the toggle group too. */
const TOGGLE_VARIANTS = { default: 'Default', outline: 'Outline' };

/** The sizes of `Toggle`, as `ToggleSize`. */
const TOGGLE_SIZES = { sm: 'Sm', default: 'Default', lg: 'Lg' };

const TOGGLE_VARIANT = { kind: 'enum', rust: 'variant', enum: 'ToggleVariant', enumPath: 'ui::toggle', values: TOGGLE_VARIANTS };

const TOGGLE_SIZE = { kind: 'enum', rust: 'size', enum: 'ToggleSize', enumPath: 'ui::toggle', values: TOGGLE_SIZES };

const GLOBAL_ATTRIBUTES = { leptos: 'attr', dioxus: 'global' };

/** A part of the alert dialog: a class, children, no other attribute. */
function alertDialogPart(rust) {
  return {
    kind: 'component',
    rust,
    props: { className: CLASS },
    attributes: { leptos: 'none' },
    children: true,
  };
}

/** A menu part that takes a class and `inset`, drawn with children. */
function menuInsetPart(rust) {
  return {
    kind: 'component',
    rust,
    props: { className: CLASS, inset: { kind: 'bool', rust: 'inset' } },
    attributes: { leptos: 'none' },
    children: true,
  };
}

/** A menu popup's side, from the flavour crate's position module. */
const MENU_SIDE = {
  kind: 'enum',
  rust: 'side',
  enum: 'Side',
  enumCrate: 'position',
  values: { top: 'Top', right: 'Right', bottom: 'Bottom', left: 'Left' },
};

/** A menu popup's alignment, from the flavour crate's position module. */
const MENU_ALIGN = {
  kind: 'enum',
  rust: 'align',
  enum: 'Align',
  enumCrate: 'position',
  values: { start: 'Start', center: 'Center', end: 'End' },
};

/** An alert dialog button: a `Button`'s look that closes the dialog. */
function alertDialogButton(rust) {
  return {
    kind: 'component',
    rust,
    props: {
      variant: { kind: 'enum', rust: 'variant', enum: 'ButtonVariant', enumPath: 'ui::button', values: BUTTON_VARIANTS },
      size: { kind: 'enum', rust: 'size', enum: 'ButtonSize', enumPath: 'ui::button', values: BUTTON_SIZES },
      className: CLASS,
      disabled: { kind: 'bool', rust: 'disabled' },
      onClick: { kind: 'event', leptos: 'on_click', dioxus: 'onclick', event: 'MouseEvent' },
    },
    attributes: { leptos: 'none' },
    children: true,
  };
}

/** A component that draws one element, with a class merged by `cn`. */
function plainPart(rust) {
  return {
    kind: 'component',
    rust,
    props: { className: CLASS },
    attributes: GLOBAL_ATTRIBUTES,
    children: true,
  };
}

/** A pagination link: a `Button`'s look drawn as an `<a>`. `PaginationLink`
 * takes a size and an active state; the previous and next links take a
 * label in their place. */
function paginationLink(rust, isPlainLink) {
  const props = {
    className: CLASS,
    href: { kind: 'string', rust: 'href' },
    isDisabled: { kind: 'bool', rust: 'is_disabled' },
    onClick: { kind: 'event', leptos: 'on_click', dioxus: 'onclick', event: 'MouseEvent' },
    'aria-label': { kind: 'string', rust: 'aria_label' },
  };
  if (isPlainLink) {
    props.isActive = { kind: 'bool', rust: 'is_active' };
    props.size = { kind: 'enum', rust: 'size', enum: 'ButtonSize', enumPath: 'ui::button', values: BUTTON_SIZES };
  } else {
    props.label = { kind: 'string', rust: 'label' };
  }
  return {
    kind: 'component',
    rust,
    props,
    attributes: GLOBAL_ATTRIBUTES,
    children: isPlainLink,
  };
}

/** The products of `lib::brand_logos`, by their keys in ndekoui's
 * `BRANDS`, as `BrandSlug` variants. */
/** A brand tile's sizes, as `BrandTileSize`'s variants. */
const BRAND_TILE_SIZES = { sm: 'Sm', md: 'Md', lg: 'Lg', xl: 'Xl', '2xl': 'Xxl' };

/** The edge an inline sheet rises from, as `InlineSheetSide`'s variants. */
const INLINE_SHEET_SIDES = { bottom: 'Bottom', start: 'Start', center: 'Center' };

/** The control that closes an inline sheet, as `InlineSheetCloser`'s
 * variants. */
const INLINE_SHEET_CLOSERS = { button: 'Button', grip: 'Grip', none: 'None' };

/** Where a morph button's work stands, as `MorphState`'s variants. */
const MORPH_STATES = { idle: 'Idle', busy: 'Busy', done: 'Done' };

/** A tool call's status, `CallStatus` in `lib::agent_run`. */
const CALL_STATUSES = { queued: 'Queued', running: 'Running', waiting: 'Waiting', done: 'Done', failed: 'Failed' };

/** A mesh tile's sizes, as `MeshTileSize`'s variants. */
const MESH_TILE_SIZES = { sm: 'Sm', md: 'Md', lg: 'Lg' };
const COMPANY_MARK_SIZES = { sm: 'Sm', md: 'Md', lg: 'Lg' };

const BRAND_SLUGS = {
  box: 'Box',
  confluence: 'Confluence',
  element: 'Element',
  dropbox: 'Dropbox',
  figma: 'Figma',
  github: 'GitHub',
  gitlab: 'GitLab',
  gmail: 'Gmail',
  googledocs: 'GoogleDocs',
  googledrive: 'GoogleDrive',
  googlemeet: 'GoogleMeet',
  gusto: 'Gusto',
  jira: 'Jira',
  linear: 'Linear',
  loom: 'Loom',
  mattermost: 'Mattermost',
  notion: 'Notion',
  paypal: 'PayPal',
  quickbooks: 'QuickBooks',
  revolut: 'Revolut',
  sentry: 'Sentry',
  square: 'Square',
  stripe: 'Stripe',
  telegram: 'Telegram',
  bitbucket: 'Bitbucket',
  xero: 'Xero',
  zapier: 'Zapier',
  zoom: 'Zoom',
  openai: 'OpenAi',
  anthropic: 'Anthropic',
  claude: 'Claude',
  gemini: 'Gemini',
  deepseek: 'DeepSeek',
  mistral: 'Mistral',
  meta: 'Meta',
  xai: 'Xai',
  grok: 'Grok',
  perplexity: 'Perplexity',
  cohere: 'Cohere',
  groq: 'Groq',
  qwen: 'Qwen',
  githubcopilot: 'GitHubCopilot',
  huggingface: 'HuggingFace',
  ollama: 'Ollama',
  openrouter: 'OpenRouter',
  cursor: 'Cursor',
  elevenlabs: 'ElevenLabs',
  replicate: 'Replicate',
  langchain: 'LangChain',
  vercel: 'Vercel',
  supabase: 'Supabase',
  postgresql: 'PostgreSql',
  cloudflare: 'Cloudflare',
  google: 'Google',
  googlecalendar: 'GoogleCalendar',
  discord: 'Discord',
  whatsapp: 'WhatsApp',
  youtube: 'YouTube',
  shopify: 'Shopify',
  hubspot: 'HubSpot',
  airtable: 'Airtable',
  zendesk: 'Zendesk',
  intercom: 'Intercom',
  asana: 'Asana',
  trello: 'Trello',
  visa: 'Visa',
  mastercard: 'MasterCard',
  americanexpress: 'AmericanExpress',
  applepay: 'ApplePay',
  googlepay: 'GooglePay',
  claudecode: 'ClaudeCode',
  codex: 'Codex',
  windsurf: 'Windsurf',
  zed: 'Zed',
  mcp: 'Mcp',
};

/** The fields of `lib::brand_logos::Brand` an item reads. */
const BRAND_FIELDS = new Map([
  ['slug', { rust: 'slug', type: 'str' }],
  ['title', { rust: 'title', type: 'str' }],
  ['hex', { rust: 'hex', type: 'str' }],
]);

/** The fields of `ItemLabel`, the value and the label of an item a
 * combobox's list draws. */
const ITEM_LABEL_FIELDS = new Map([
  ['value', { rust: 'value', type: 'String' }],
  ['label', { rust: 'label', type: 'String' }],
]);

/** A part of `ui::table`: one element, with a class merged by `cn`, the
 * global attributes and those of its element in `elementProps`. */
function tablePart(rust, elementProps) {
  return {
    kind: 'component',
    rust,
    props: { className: CLASS },
    attributes: { ...GLOBAL_ATTRIBUTES, elementProps },
    children: true,
  };
}

/** The props of `Tabs`: the chosen tab, a string value. */
const TABS_ROOT_PROPS = {
  value: { kind: 'string', rust: 'value' },
  defaultValue: { kind: 'string', rust: 'default_value' },
  onValueChange: {
    kind: 'event',
    leptos: 'on_value_change',
    dioxus: 'on_value_change',
    event: 'value',
    value: 'String',
  },
  orientation: {
    kind: 'enum',
    rust: 'orientation',
    enum: 'Orientation',
    enumCrate: true,
    values: { horizontal: 'Horizontal', vertical: 'Vertical' },
  },
  className: CLASS,
};

/** `TabsTab`, also exported as `TabsTrigger`. */
function tabsTab() {
  return {
    kind: 'component',
    rust: 'TabsTab',
    props: {
      value: { kind: 'string', rust: 'value', required: true },
      disabled: { kind: 'bool', rust: 'disabled' },
      id: { kind: 'string', rust: 'id' },
      className: CLASS,
    },
    attributes: GLOBAL_ATTRIBUTES,
    children: true,
  };
}

/** `TabsPanel`, also exported as `TabsContent`. */
function tabsPanel() {
  return {
    kind: 'component',
    rust: 'TabsPanel',
    childrenFn: true,
    props: {
      value: { kind: 'string', rust: 'value', required: true },
      keepMounted: { kind: 'bool', rust: 'keep_mounted' },
      id: { kind: 'string', rust: 'id' },
      className: CLASS,
    },
    attributes: GLOBAL_ATTRIBUTES,
    children: true,
  };
}

/** `CollapsibleContent`, also exported as `CollapsiblePanel`. */
function collapsibleContent() {
  return {
    ...plainPart('CollapsibleContent'),
    childrenFn: true,
    props: {
      className: CLASS,
      id: { kind: 'string', rust: 'id' },
      keepMounted: { kind: 'bool', rust: 'keep_mounted' },
      hiddenUntilFound: { kind: 'bool', rust: 'hidden_until_found' },
    },
  };
}

/** A part of `ui::field` that draws one element with a class and an `id`. */
function fieldPart(rust) {
  return {
    kind: 'component',
    rust,
    props: { className: CLASS, id: { kind: 'string', rust: 'id' } },
    attributes: GLOBAL_ATTRIBUTES,
    children: true,
  };
}

export const MODULES = {
  '@/registry/ndeko/ui/button': {
    item: 'button',
    path: 'ui::button',
    exports: {
      Button: {
        kind: 'component',
        rust: 'Button',
        props: {
          variant: { kind: 'enum', rust: 'variant', enum: 'ButtonVariant', values: BUTTON_VARIANTS },
          size: { kind: 'enum', rust: 'size', enum: 'ButtonSize', values: BUTTON_SIZES },
          className: CLASS,
          disabled: { kind: 'bool', rust: 'disabled' },
          focusableWhenDisabled: { kind: 'bool', rust: 'focusable_when_disabled' },
          type: { kind: 'string', rust: 'r#type' },
          role: { kind: 'string', rust: 'role' },
          tabIndex: { kind: 'number', rust: 'tabindex', number: 'i32' },
          onClick: { kind: 'event', leptos: 'on_click', dioxus: 'onclick', event: 'MouseEvent' },
          onMouseDown: { kind: 'event', leptos: 'on_mouse_down', dioxus: 'onmousedown', event: 'MouseEvent' },
          onPointerDown: { kind: 'event', leptos: 'on_pointer_down', dioxus: 'onpointerdown', event: 'PointerEvent' },
          onKeyDown: { kind: 'event', leptos: 'on_key_down', dioxus: 'onkeydown', event: 'KeyboardEvent' },
          onKeyUp: { kind: 'event', leptos: 'on_key_up', dioxus: 'onkeyup', event: 'KeyboardEvent' },
          render: { kind: 'render-link', rust: 'href' },
          nativeButton: { kind: 'drop' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
    },
  },
  '@/registry/ndeko/ui/badge': {
    item: 'badge',
    path: 'ui::badge',
    exports: {
      Badge: {
        kind: 'component',
        rust: 'Badge',
        props: {
          variant: { kind: 'enum', rust: 'variant', enum: 'BadgeVariant', values: BADGE_VARIANTS },
          className: CLASS,
          render: {
            kind: 'render-element',
            classes: 'badge_variants',
            variant: 'variant',
            defaultVariant: 'Default',
            slot: 'badge',
          },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
    },
  },
  '@/registry/ndeko/ui/chip': {
    item: 'chip',
    path: 'ui::chip',
    exports: {
      Chip: {
        kind: 'component',
        rust: 'Chip',
        props: { className: CLASS, color: { kind: 'string', rust: 'color' } },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
    },
  },
  '@/registry/ndeko/ui/kbd': {
    item: 'kbd',
    path: 'ui::kbd',
    exports: { Kbd: plainPart('Kbd'), KbdGroup: plainPart('KbdGroup') },
  },
  '@/registry/ndeko/ui/card': {
    item: 'card',
    path: 'ui::card',
    exports: {
      Card: plainPart('Card'),
      CardHeader: plainPart('CardHeader'),
      CardTitle: plainPart('CardTitle'),
      CardDescription: plainPart('CardDescription'),
      CardAction: plainPart('CardAction'),
      CardContent: plainPart('CardContent'),
      CardFooter: plainPart('CardFooter'),
    },
  },
  '@/registry/ndeko/ui/avatar': {
    item: 'avatar',
    path: 'ui::avatar',
    // `AvatarImage` and the fallback's `delay` get their rows with the first
    // file that needs them and nothing else missing, so a check covers each.
    exports: {
      Avatar: {
        kind: 'component',
        rust: 'Avatar',
        props: {
          seed: { kind: 'string', rust: 'seed' },
          className: CLASS,
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      AvatarFallback: plainPart('AvatarFallback'),
    },
  },
  '@/registry/ndeko/ui/status-orb': {
    item: 'status-orb',
    path: 'ui::status_orb',
    enums: [['StatusOrbTone', { name: 'StatusOrbTone', variants: STATUS_ORB_TONES }]],
    exports: {
      StatusOrbTone: { kind: 'enum-type', rust: 'StatusOrbTone' },
      StatusOrb: {
        kind: 'component',
        rust: 'StatusOrb',
        props: {
          tone: { kind: 'enum', rust: 'tone', enum: 'StatusOrbTone', values: STATUS_ORB_TONES, required: true },
          size: { kind: 'enum', rust: 'size', enum: 'StatusOrbSize', values: STATUS_ORB_SIZES },
          glyph: { kind: 'view', rust: 'glyph' },
          className: CLASS,
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: false,
      },
    },
  },
  '@/registry/ndeko/ui/skeleton': {
    item: 'skeleton',
    path: 'ui::skeleton',
    exports: { Skeleton: plainPart('Skeleton') },
  },
  // Ink with grain behind a surface's content. It takes no other attribute.
  '@/registry/ndeko/ui/wash': {
    item: 'wash',
    path: 'ui::wash',
    exports: {
      Wash: {
        kind: 'component',
        rust: 'Wash',
        props: {
          color: { kind: 'string', rust: 'color' },
          shape: {
            kind: 'enum',
            rust: 'shape',
            enum: 'WashShape',
            values: { top: 'Top', cover: 'Cover', bar: 'Bar' },
          },
          isShown: { kind: 'bool', rust: 'is_shown' },
          className: CLASS,
        },
        attributes: { leptos: 'none' },
        children: false,
      },
    },
  },
  // The round check on a chosen row; a label makes it spoken.
  '@/registry/ndeko/ui/selected-mark': {
    item: 'selected-mark',
    path: 'ui::selected_mark',
    exports: {
      SelectedMark: {
        kind: 'component',
        rust: 'SelectedMark',
        props: { label: { kind: 'string', rust: 'label' }, className: CLASS },
        attributes: { leptos: 'none' },
        children: false,
      },
    },
  },
  // A small ghost button that copies a text.
  '@/registry/ndeko/ui/copy-button': {
    item: 'copy-button',
    path: 'ui::copy_button',
    exports: {
      CopyButton: {
        kind: 'component',
        rust: 'CopyButton',
        props: {
          text: { kind: 'string', rust: 'text', required: true },
          label: { kind: 'string', rust: 'label', required: true },
          className: CLASS,
        },
        attributes: { leptos: 'none' },
        children: false,
      },
    },
  },
  // A check in a chip that draws itself.
  '@/registry/ndeko/ui/drawn-check': {
    item: 'drawn-check',
    path: 'ui::drawn_check',
    exports: {
      DrawnCheck: {
        kind: 'component',
        rust: 'DrawnCheck',
        props: {
          tone: {
            kind: 'enum',
            rust: 'tone',
            enum: 'DrawnCheckTone',
            values: { primary: 'Primary', success: 'Success' },
          },
          entrance: {
            kind: 'enum',
            rust: 'entrance',
            enum: 'DrawnCheckEntrance',
            values: { pop: 'Pop', draw: 'Draw', 'draw-in-view': 'DrawInView' },
          },
          pace: {
            kind: 'enum',
            rust: 'pace',
            enum: 'DrawnCheckPace',
            values: { quick: 'Quick', calm: 'Calm' },
          },
          label: { kind: 'string', rust: 'label' },
          className: CLASS,
        },
        attributes: { leptos: 'none' },
        children: false,
      },
    },
  },
  // A chat's motion: `Swap` trades its content when its key changes, `Fold`
  // folds its content open and shut. Swap's `variants` has no row.
  '@/registry/ndeko/ui/chat-motion': {
    item: 'chat-motion',
    path: 'ui::chat_motion',
    exports: {
      Swap: {
        kind: 'component',
        rust: 'Swap',
        props: {
          swapKey: { kind: 'string', rust: 'swap_key', required: true },
          className: CLASS,
        },
        attributes: { leptos: 'none' },
        children: true,
        childrenFn: true,
      },
      Fold: {
        kind: 'component',
        rust: 'Fold',
        props: {
          open: { kind: 'bool', rust: 'open', required: true },
          id: { kind: 'string', rust: 'id' },
          className: CLASS,
          contentClassName: { kind: 'string', rust: 'content_class' },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
    },
  },
  // A site's main menu, with a panel under each trigger. A link's other
  // attributes (`href`) go on its `<a>`.
  '@/registry/ndeko/ui/navigation-menu': {
    item: 'navigation-menu',
    path: 'ui::navigation_menu',
    exports: {
      NavigationMenu: {
        kind: 'component',
        rust: 'NavigationMenu',
        context: true,
        props: { className: CLASS, defaultValue: { kind: 'string', rust: 'default_value' } },
        attributes: { leptos: 'none' },
        children: true,
      },
      NavigationMenuList: alertDialogPart('NavigationMenuList'),
      NavigationMenuItem: {
        kind: 'component',
        rust: 'NavigationMenuItem',
        props: { value: { kind: 'string', rust: 'value' }, className: CLASS },
        attributes: { leptos: 'none' },
        children: true,
      },
      NavigationMenuTrigger: {
        kind: 'component',
        rust: 'NavigationMenuTrigger',
        props: { className: CLASS, disabled: { kind: 'bool', rust: 'disabled' } },
        attributes: { leptos: 'none' },
        children: true,
        childrenFn: true,
      },
      NavigationMenuContent: {
        kind: 'component',
        rust: 'NavigationMenuContent',
        props: { className: CLASS },
        attributes: { leptos: 'none' },
        children: true,
        childrenFn: true,
      },
      NavigationMenuLink: {
        kind: 'component',
        rust: 'NavigationMenuLink',
        props: {
          active: { kind: 'bool', rust: 'active' },
          closeOnClick: { kind: 'bool', rust: 'close_on_click' },
          className: CLASS,
        },
        attributes: { ...GLOBAL_ATTRIBUTES, dioxusExtra: 'a', elementProps: ['href'] },
        children: true,
      },
      navigationMenuTriggerStyle: {
        kind: 'const',
        rust: 'NAVIGATION_MENU_TRIGGER_STYLE',
        type: 'str',
        literal:
          'inline-flex h-8 items-center justify-center gap-1 rounded-md px-3 text-[13px] font-medium text-muted-foreground outline-none transition-colors hover:bg-foreground/5 hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25 data-popup-open:bg-foreground/5 data-popup-open:text-foreground',
      },
    },
  },
  '@/registry/ndeko/ui/scroll-area': {
    item: 'scroll-area',
    path: 'ui::scroll_area',
    exports: { ScrollArea: plainPart('ScrollArea') },
  },
  '@/registry/ndeko/ui/accordion': {
    item: 'accordion',
    path: 'ui::accordion',
    exports: {
      Accordion: {
        kind: 'component',
        rust: 'Accordion',
        context: true,
        props: {
          defaultValue: { kind: 'texts', rust: 'default_value' },
          multiple: { kind: 'bool', rust: 'multiple' },
          className: CLASS,
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      AccordionItem: {
        kind: 'component',
        rust: 'AccordionItem',
        context: true,
        props: {
          value: { kind: 'string', rust: 'value' },
          disabled: { kind: 'bool', rust: 'disabled' },
          className: CLASS,
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      AccordionTrigger: plainPart('AccordionTrigger'),
      AccordionContent: { ...plainPart('AccordionContent'), childrenFn: true },
    },
  },
  '@/registry/ndeko/ui/collapsible': {
    item: 'collapsible',
    path: 'ui::collapsible',
    exports: {
      Collapsible: {
        kind: 'component',
        rust: 'Collapsible',
        context: true,
        props: {
          defaultOpen: { kind: 'bool', rust: 'default_open' },
          open: { kind: 'bool', rust: 'open' },
          onOpenChange: {
            kind: 'event',
            leptos: 'on_open_change',
            dioxus: 'on_open_change',
            event: 'value',
            value: 'bool',
          },
          className: CLASS,
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      CollapsibleTrigger: {
        kind: 'component',
        rust: 'CollapsibleTrigger',
        props: {
          className: CLASS,
          render: { kind: 'render-button', rust: 'class' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      CollapsibleContent: collapsibleContent(),
      // ndekoui exports `CollapsibleContent` under this name too.
      CollapsiblePanel: collapsibleContent(),
    },
  },
  '@/registry/ndeko/ui/toggle-group': {
    item: 'toggle-group',
    path: 'ui::toggle_group',
    exports: {
      ToggleGroup: {
        kind: 'component',
        rust: 'ToggleGroup',
        // Its items read the group's pressed values from its context.
        context: true,
        props: {
          variant: TOGGLE_VARIANT,
          size: TOGGLE_SIZE,
          className: CLASS,
          travel: { kind: 'bool', rust: 'travel' },
          indicatorClassName: { kind: 'string', rust: 'indicator_class' },
          multiple: { kind: 'bool', rust: 'multiple' },
          // The pressed values, as a list of texts the caller holds.
          value: { kind: 'texts', rust: 'value' },
          onValueChange: {
            kind: 'event',
            leptos: 'on_value_change',
            dioxus: 'on_value_change',
            event: 'value',
            value: 'vec:String',
          },
          disabled: { kind: 'bool', rust: 'disabled' },
          loopFocus: { kind: 'bool', rust: 'loop_focus' },
          orientation: {
            kind: 'enum',
            rust: 'orientation',
            enum: 'Orientation',
            enumCrate: true,
            values: { horizontal: 'Horizontal', vertical: 'Vertical' },
          },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      ToggleGroupItem: {
        kind: 'component',
        rust: 'ToggleGroupItem',
        props: {
          variant: TOGGLE_VARIANT,
          size: TOGGLE_SIZE,
          className: CLASS,
          value: { kind: 'string', rust: 'value' },
          disabled: { kind: 'bool', rust: 'disabled' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
    },
  },
  // One toggle button on its own.
  '@/registry/ndeko/ui/toggle': {
    item: 'toggle',
    path: 'ui::toggle',
    exports: {
      Toggle: {
        kind: 'component',
        rust: 'Toggle',
        props: {
          variant: TOGGLE_VARIANT,
          size: TOGGLE_SIZE,
          className: CLASS,
          pressed: { kind: 'bool', rust: 'pressed' },
          defaultPressed: { kind: 'bool', rust: 'default_pressed' },
          onPressedChange: {
            kind: 'event',
            leptos: 'on_pressed_change',
            dioxus: 'on_pressed_change',
            event: 'value',
            value: 'bool',
          },
          disabled: { kind: 'bool', rust: 'disabled' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
    },
  },
  '@/registry/ndeko/ui/separator': {
    item: 'separator',
    path: 'ui::separator',
    exports: {
      Separator: {
        kind: 'component',
        rust: 'Separator',
        props: {
          className: CLASS,
          orientation: {
            kind: 'enum',
            rust: 'orientation',
            enum: 'Orientation',
            enumCrate: true,
            values: { horizontal: 'Horizontal', vertical: 'Vertical' },
          },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: false,
      },
    },
  },
  '@/registry/ndeko/ui/textarea': {
    item: 'textarea',
    path: 'ui::textarea',
    exports: {
      Textarea: {
        kind: 'component',
        rust: 'Textarea',
        props: {
          className: CLASS,
          defaultValue: { kind: 'string', rust: 'default_value' },
          value: { kind: 'string', rust: 'value' },
          onChange: {
            kind: 'event',
            leptos: 'on_value_change',
            dioxus: 'on_value_change',
            event: 'change',
            value: 'String',
          },
          onKeyDown: { kind: 'event', leptos: 'on:keydown', dioxus: 'onkeydown', event: 'KeyboardEvent' },
        },
        attributes: {
          ...GLOBAL_ATTRIBUTES,
          dioxusExtra: 'textarea',
          elementProps: ['required', 'rows', 'disabled', 'readOnly', 'maxLength'],
        },
        children: false,
      },
    },
  },
  '@/registry/ndeko/ui/input': {
    item: 'input',
    path: 'ui::input',
    exports: {
      Input: {
        kind: 'component',
        rust: 'Input',
        props: {
          className: CLASS,
          size: { kind: 'enum', rust: 'size', enum: 'ControlSize', enumPath: 'lib::recipes', values: CONTROL_SIZES },
          id: { kind: 'string', rust: 'id' },
          disabled: { kind: 'bool', rust: 'disabled' },
          defaultValue: { kind: 'string', rust: 'default_value' },
          value: { kind: 'string', rust: 'value' },
          onChange: {
            kind: 'event',
            leptos: 'on_value_change',
            dioxus: 'on_value_change',
            event: 'change',
            value: 'String',
            // `(event) => handleInputChange(event, 0)`: a hook's method that
            // reads the field's event itself takes the element's input event.
            rawEvent: { leptos: 'on:input', dioxus: 'oninput' },
          },
          onBlur: { kind: 'event', leptos: 'on:blur', dioxus: 'onblur', event: 'FocusEvent' },
          onKeyDown: { kind: 'event', leptos: 'on:keydown', dioxus: 'onkeydown', event: 'KeyboardEvent' },
          ref: { kind: 'node-ref' },
        },
        attributes: {
          ...GLOBAL_ATTRIBUTES,
          dioxusExtra: 'input',
          elementProps: ['type', 'inputMode', 'readOnly', 'required', 'autoComplete'],
        },
        children: false,
      },
    },
  },
  '@/registry/ndeko/ui/select-native': {
    item: 'select-native',
    path: 'ui::select_native',
    exports: {
      SelectNative: {
        kind: 'component',
        rust: 'SelectNative',
        props: {
          className: CLASS,
          multiple: { kind: 'bool', rust: 'multiple' },
          defaultValue: { kind: 'selected-options' },
        },
        attributes: {
          ...GLOBAL_ATTRIBUTES,
          dioxusExtra: 'select',
          elementProps: ['disabled', 'required'],
        },
        childrenFn: true,
      },
    },
  },
  '@/registry/ndeko/ui/alert-dialog': {
    item: 'alert-dialog',
    path: 'ui::alert_dialog',
    exports: {
      AlertDialog: {
        kind: 'component',
        rust: 'AlertDialog',
        context: true,
        props: {
          open: { kind: 'bool', rust: 'open' },
          defaultOpen: { kind: 'bool', rust: 'default_open' },
          onOpenChange: {
            kind: 'event',
            leptos: 'on_open_change',
            dioxus: 'on_open_change',
            event: 'value',
            value: 'bool',
          },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      AlertDialogTrigger: {
        kind: 'component',
        rust: 'AlertDialogTrigger',
        props: {
          className: CLASS,
          disabled: { kind: 'bool', rust: 'disabled' },
          render: { kind: 'render-button', rust: 'class' },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      AlertDialogContent: { ...alertDialogPart('AlertDialogContent'), childrenFn: true },
      AlertDialogHeader: alertDialogPart('AlertDialogHeader'),
      AlertDialogFooter: alertDialogPart('AlertDialogFooter'),
      AlertDialogTitle: alertDialogPart('AlertDialogTitle'),
      AlertDialogDescription: alertDialogPart('AlertDialogDescription'),
      AlertDialogAction: alertDialogButton('AlertDialogAction'),
      AlertDialogCancel: alertDialogButton('AlertDialogCancel'),
    },
  },
  '@/registry/ndeko/ui/breadcrumb': {
    item: 'breadcrumb',
    path: 'ui::breadcrumb',
    exports: {
      Breadcrumb: {
        kind: 'component',
        rust: 'Breadcrumb',
        props: { 'aria-label': { kind: 'string', rust: 'aria_label' } },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      BreadcrumbList: plainPart('BreadcrumbList'),
      BreadcrumbItem: plainPart('BreadcrumbItem'),
      BreadcrumbLink: {
        kind: 'component',
        rust: 'BreadcrumbLink',
        props: { className: CLASS, href: { kind: 'string', rust: 'href' } },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      BreadcrumbPage: plainPart('BreadcrumbPage'),
      BreadcrumbSeparator: plainPart('BreadcrumbSeparator'),
      BreadcrumbEllipsis: { ...plainPart('BreadcrumbEllipsis'), children: false },
    },
  },
  '@/registry/ndeko/ui/tooltip': {
    item: 'tooltip',
    path: 'ui::tooltip',
    exports: {
      TooltipProvider: {
        kind: 'component',
        rust: 'TooltipProvider',
        props: { delay: { kind: 'number', rust: 'delay', number: 'u32' } },
        attributes: { leptos: 'none' },
        children: true,
      },
      Tooltip: {
        kind: 'component',
        rust: 'Tooltip',
        context: true,
        props: {
          defaultOpen: { kind: 'bool', rust: 'default_open' },
          disabled: { kind: 'bool', rust: 'disabled' },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      TooltipTrigger: {
        kind: 'component',
        rust: 'TooltipTrigger',
        props: {
          className: CLASS,
          delay: { kind: 'number', rust: 'delay', number: 'u32' },
          closeDelay: { kind: 'number', rust: 'close_delay', number: 'u32' },
          closeOnClick: { kind: 'bool', rust: 'close_on_click' },
          render: {
            kind: 'render-button',
            rust: 'class',
            buttonProps: { disabled: 'button_disabled', focusableWhenDisabled: 'focusable_when_disabled' },
            plain: 'plain',
          },
          onClick: { kind: 'event', leptos: 'on_click', dioxus: 'onclick', event: 'MouseEvent' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      TooltipContent: {
        kind: 'component',
        rust: 'TooltipContent',
        props: {
          className: CLASS,
          glide: { kind: 'bool', rust: 'glide' },
          side: {
            kind: 'enum',
            rust: 'side',
            enum: 'Side',
            values: { top: 'Top', right: 'Right', bottom: 'Bottom', left: 'Left' },
          },
        },
        attributes: { leptos: 'none' },
        childrenFn: true,
      },
    },
  },
  '@/registry/ndeko/ui/hover-card': {
    item: 'hover-card',
    path: 'ui::hover_card',
    exports: {
      HoverCard: {
        kind: 'component',
        rust: 'HoverCard',
        context: true,
        props: {
          defaultOpen: { kind: 'bool', rust: 'default_open' },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      HoverCardTrigger: {
        kind: 'component',
        rust: 'HoverCardTrigger',
        props: {
          className: CLASS,
          delay: { kind: 'number', rust: 'delay', number: 'u32' },
          closeDelay: { kind: 'number', rust: 'close_delay', number: 'u32' },
        },
        attributes: { ...GLOBAL_ATTRIBUTES, elementProps: ['href'] },
        children: true,
      },
      HoverCardContent: {
        kind: 'component',
        rust: 'HoverCardContent',
        props: {
          className: CLASS,
          showArrow: { kind: 'bool', rust: 'show_arrow' },
          sideOffset: { kind: 'number', rust: 'side_offset', number: 'f64' },
          alignOffset: { kind: 'number', rust: 'align_offset', number: 'f64' },
          side: {
            kind: 'enum',
            rust: 'side',
            enum: 'Side',
            values: { top: 'Top', right: 'Right', bottom: 'Bottom', left: 'Left' },
          },
          align: {
            kind: 'enum',
            rust: 'align',
            enum: 'Align',
            values: { start: 'Start', center: 'Center', end: 'End' },
          },
        },
        attributes: { leptos: 'none' },
        childrenFn: true,
      },
    },
  },
  '@/registry/ndeko/ui/animated-size': {
    item: 'animated-size',
    path: 'ui::animated_size',
    exports: {
      AnimatedSize: {
        kind: 'component',
        rust: 'AnimatedSize',
        props: {
          className: CLASS,
          contentClassName: { kind: 'string', rust: 'content_class' },
          axis: {
            kind: 'enum',
            rust: 'axis',
            enum: 'SizeAxis',
            values: { height: 'Height', width: 'Width', both: 'Both' },
          },
          as: { kind: 'enum', rust: 'r#as', enum: 'AnimatedSizeAs', values: { div: 'Div', span: 'Span' } },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
    },
  },
  '@/components/core/word-roll': {
    item: 'motion-word-roll',
    path: 'core::word_roll',
    exports: {
      WordRoll: {
        kind: 'component',
        rust: 'WordRoll',
        props: {
          text: { kind: 'string', rust: 'text' },
          value: { kind: 'number', rust: 'value', number: 'f64' },
          direction: {
            kind: 'enum',
            rust: 'direction',
            enum: 'WordRollDirection',
            values: { up: 'Up', down: 'Down' },
          },
          accessibleText: { kind: 'string', rust: 'accessible_text' },
          labels: { kind: 'texts', rust: 'labels' },
          className: CLASS,
        },
        attributes: { leptos: 'none', dioxus: 'none' },
        children: false,
      },
    },
  },
  '@/components/core/motion-number': {
    item: 'motion-number',
    path: 'core::motion_number',
    exports: {
      MotionNumber: {
        kind: 'component',
        rust: 'MotionNumber',
        props: {
          value: { kind: 'number', rust: 'value', number: 'f64', required: true },
          className: CLASS,
          prefix: { kind: 'string', rust: 'prefix' },
          suffix: { kind: 'string', rust: 'suffix' },
          format: { kind: 'number-format-options', rust: 'format' },
          locale: {
            kind: 'enum',
            rust: 'locale',
            enum: 'NumberLocale',
            enumCrate: 'number_format',
            values: { en: 'En', 'en-US': 'EnUs', 'en-IE': 'EnIe' },
          },
        },
        attributes: { leptos: 'none', dioxus: 'none' },
        children: false,
      },
    },
  },
  '@/registry/ndeko/lib/recipes': {
    item: 'recipes',
    path: 'lib::recipes',
    exports: {
      FOCUS_RING: {
        kind: 'const',
        rust: 'FOCUS_RING',
        type: 'str',
        literal: 'focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25',
      },
      CONTROL_RECIPE: {
        kind: 'const',
        rust: 'CONTROL_RECIPE',
        type: 'str',
        literal:
          'w-full min-w-0 rounded-md border border-transparent bg-card text-base text-foreground shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 outline-none transition-[color,box-shadow,border-color] duration-150 selection:bg-primary selection:text-primary-foreground placeholder:text-muted-foreground/75 md:text-[13px] dark:bg-foreground/[0.04] dark:ring-foreground/15 focus-visible:border-foreground/30 focus-visible:ring-[3px] focus-visible:ring-ring/25 dark:focus-visible:border-foreground/25 dark:focus-visible:ring-ring/25 aria-invalid:border-destructive/60 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 data-invalid:border-destructive/60 data-invalid:ring-destructive/20 dark:data-invalid:ring-destructive/40 disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50',
      },
      POPUP_TRANSITION: {
        kind: 'const',
        rust: 'POPUP_TRANSITION',
        type: 'str',
        literal:
          'origin-(--transform-origin) transition-[opacity,scale] duration-150 ease-(--ease-out-strong) data-ending-style:duration-100 data-starting-style:scale-95 data-starting-style:opacity-0 data-ending-style:scale-95 data-ending-style:opacity-0',
      },
      MENU_POPUP: {
        kind: 'const',
        rust: 'MENU_POPUP',
        type: 'str',
        literal:
          'surface-raised max-h-(--available-height) min-w-48 overflow-y-auto rounded-xl p-1 outline-none origin-(--transform-origin) transition-[opacity,scale] duration-150 ease-(--ease-out-strong) data-ending-style:duration-100 data-starting-style:scale-95 data-starting-style:opacity-0 data-ending-style:scale-95 data-ending-style:opacity-0',
      },
      MENU_ITEM: {
        kind: 'const',
        rust: 'MENU_ITEM',
        type: 'str',
        literal:
          'relative flex h-8 w-full cursor-default select-none items-center gap-2.5 rounded-md px-2 text-[13px] text-foreground outline-none data-highlighted:bg-foreground/5 data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*=\'size-\'])]:size-4 [&_svg:not([class*=\'text-\'])]:text-muted-foreground',
      },
      MENU_ITEM_DESTRUCTIVE: {
        kind: 'const',
        rust: 'MENU_ITEM_DESTRUCTIVE',
        type: 'str',
        literal:
          'text-destructive-ink data-highlighted:bg-destructive/10 [&_svg:not([class*=\'text-\'])]:text-destructive-ink',
      },
      MENU_LABEL: {
        kind: 'const',
        rust: 'MENU_LABEL',
        type: 'str',
        literal:
          'px-2 py-1.5 text-xs font-medium text-muted-foreground',
      },
      MENU_SEPARATOR: {
        kind: 'const',
        rust: 'MENU_SEPARATOR',
        type: 'str',
        literal:
          '-mx-1 my-1 h-(--hairline) bg-border',
      },
      MENU_SHORTCUT: {
        kind: 'const',
        rust: 'MENU_SHORTCUT',
        type: 'str',
        literal:
          'ml-auto text-xs tabular-nums tracking-normal text-muted-foreground',
      },
      OVERLAY_BACKDROP: {
        kind: 'const',
        rust: 'OVERLAY_BACKDROP',
        type: 'str',
        literal:
          'fixed inset-0 z-50 bg-black/40 backdrop-blur-xs transition-opacity duration-200 data-starting-style:opacity-0 data-ending-style:opacity-0',
      },
    },
  },
  '@/registry/ndeko/ui/table': {
    item: 'table',
    path: 'ui::table',
    exports: {
      Table: tablePart('Table', []),
      TableHeader: tablePart('TableHeader', []),
      TableBody: tablePart('TableBody', []),
      TableFooter: tablePart('TableFooter', []),
      TableRow: tablePart('TableRow', []),
      TableHead: tablePart('TableHead', ['colSpan', 'rowSpan', 'scope']),
      TableCell: tablePart('TableCell', ['colSpan', 'rowSpan']),
      TableCaption: tablePart('TableCaption', []),
    },
  },
  '@/registry/ndeko/lib/brand-logos': {
    item: 'brand-logos',
    path: 'lib::brand_logos',
    enums: [['BrandSlug', { name: 'BrandSlug', variants: BRAND_SLUGS }]],
    structs: [['Brand', BRAND_FIELDS]],
    exports: {
      BrandSlug: { kind: 'enum-type', rust: 'BrandSlug' },
      // `BRANDS[slug]` is `slug.brand()`.
      BRANDS: { kind: 'enum-record', enum: 'BrandSlug', method: 'brand', struct: 'Brand' },
      BrandLogo: {
        kind: 'component',
        rust: 'BrandLogo',
        props: {
          brand: { kind: 'value', rust: 'brand', type: 'enum:BrandSlug' },
          title: { kind: 'string', rust: 'title' },
          className: CLASS,
        },
        children: false,
      },
    },
  },
  // A button whose label and icon follow its work: idle, busy, done. A
  // `Record<MorphState, string>` constant of the file is its `MorphLabels`.
  '@/registry/ndeko/ui/morph-button': {
    item: 'morph-button',
    path: 'ui::morph_button',
    enums: [['MorphState', { name: 'MorphState', variants: MORPH_STATES }]],
    exports: {
      MorphButton: {
        kind: 'component',
        rust: 'MorphButton',
        props: {
          state: { kind: 'enum', rust: 'state', enum: 'MorphState', values: MORPH_STATES },
          labels: { kind: 'value', rust: 'labels', type: 'struct:MorphLabels' },
          idleIcon: { kind: 'view', rust: 'idle_icon' },
          variant: { kind: 'enum', rust: 'variant', enum: 'ButtonVariant', enumPath: 'ui::button', values: BUTTON_VARIANTS },
          size: { kind: 'enum', rust: 'size', enum: 'ButtonSize', enumPath: 'ui::button', values: BUTTON_SIZES },
          className: CLASS,
          disabled: { kind: 'bool', rust: 'disabled' },
          type: { kind: 'string', rust: 'r#type' },
          onClick: { kind: 'event', leptos: 'on_click', dioxus: 'onclick', event: 'MouseEvent' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: false,
      },
      MorphState: { kind: 'enum-type', rust: 'MorphState', labels: { struct: 'MorphLabels', keys: ['idle', 'busy', 'done'] } },
    },
  },
  // A tool call's status: its glyph and its word, swapped as it changes.
  '@/registry/ndeko/ui/call-status': {
    item: 'call-status',
    path: 'ui::call_status',
    exports: {
      CallStatusMark: {
        kind: 'component',
        rust: 'CallStatusMark',
        props: {
          // Leptos takes it as a signal: it may follow state.
          status: { kind: 'enum', rust: 'status', enum: 'CallStatus', enumPath: 'lib::agent_run', values: CALL_STATUSES, reactive: true },
          className: CLASS,
        },
        attributes: { leptos: 'none' },
        children: false,
      },
    },
  },
  // A turning loader that says what it waits for to screen readers.
  '@/registry/ndeko/ui/spinner': {
    item: 'spinner',
    path: 'ui::spinner',
    exports: {
      Spinner: {
        kind: 'component',
        rust: 'Spinner',
        props: {
          className: CLASS,
          label: { kind: 'string', rust: 'label' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: false,
      },
    },
  },
  // A sheet that rises inside its block rather than over the page.
  '@/registry/ndeko/ui/inline-sheet': {
    item: 'inline-sheet',
    path: 'ui::inline_sheet',
    enums: [
      ['InlineSheetSide', { name: 'InlineSheetSide', variants: INLINE_SHEET_SIDES }],
      ['InlineSheetCloser', { name: 'InlineSheetCloser', variants: INLINE_SHEET_CLOSERS }],
    ],
    exports: {
      InlineSheet: {
        kind: 'component',
        rust: 'InlineSheet',
        props: {
          side: { kind: 'enum', rust: 'side', enum: 'InlineSheetSide', values: INLINE_SHEET_SIDES },
          isOpen: { kind: 'bool', rust: 'is_open' },
          onClose: { kind: 'event', leptos: 'on_close', dioxus: 'on_close', event: 'value' },
          label: { kind: 'string', rust: 'label' },
          labelledBy: { kind: 'string', rust: 'labelled_by' },
          describedBy: { kind: 'string', rust: 'described_by' },
          closeLabel: { kind: 'string', rust: 'close_label' },
          closer: { kind: 'enum', rust: 'closer', enum: 'InlineSheetCloser', values: INLINE_SHEET_CLOSERS },
          name: { kind: 'string', rust: 'name' },
          isModal: { kind: 'bool', rust: 'is_modal' },
          className: CLASS,
          panelClassName: { kind: 'string', rust: 'panel_class' },
        },
        children: true,
      },
      InlineSheetSide: { kind: 'enum-type', rust: 'InlineSheetSide' },
      InlineSheetCloser: { kind: 'enum-type', rust: 'InlineSheetCloser' },
    },
  },
  // A product's mark on a key cap tile (blocks' integration rows).
  '@/registry/ndeko/ui/brand-tile': {
    item: 'brand-tile',
    path: 'ui::brand_tile',
    enums: [['BrandTileSize', { name: 'BrandTileSize', variants: BRAND_TILE_SIZES }]],
    exports: {
      BrandTile: {
        kind: 'component',
        rust: 'BrandTile',
        props: {
          brand: { kind: 'value', rust: 'brand', type: 'enum:BrandSlug' },
          size: { kind: 'enum', rust: 'size', enum: 'BrandTileSize', enumPath: 'ui::brand_tile', values: BRAND_TILE_SIZES },
          title: { kind: 'string', rust: 'title' },
          className: CLASS,
        },
        children: false,
      },
      BrandTileSize: { kind: 'enum-type', rust: 'BrandTileSize' },
    },
  },
  // The mark of a company that has no logo: a shape and a colour drawn from its name.
  '@/registry/ndeko/ui/company-mark': {
    item: 'company-mark',
    path: 'ui::company_mark',
    enums: [['CompanyMarkSize', { name: 'CompanyMarkSize', variants: COMPANY_MARK_SIZES }]],
    exports: {
      CompanyMark: {
        kind: 'component',
        rust: 'CompanyMark',
        props: {
          seed: { kind: 'string', rust: 'seed' },
          size: { kind: 'enum', rust: 'size', enum: 'CompanyMarkSize', enumPath: 'ui::company_mark', values: COMPANY_MARK_SIZES },
          title: { kind: 'string', rust: 'title' },
          className: CLASS,
        },
        children: false,
      },
      CompanyMarkSize: { kind: 'enum-type', rust: 'CompanyMarkSize' },
    },
  },
  // A picture drawn from a name, for an entity without a logo.
  '@/registry/ndeko/ui/mesh-tile': {
    item: 'mesh-tile',
    path: 'ui::mesh_tile',
    enums: [['MeshTileSize', { name: 'MeshTileSize', variants: MESH_TILE_SIZES }]],
    exports: {
      MeshTile: {
        kind: 'component',
        rust: 'MeshTile',
        props: {
          seed: { kind: 'string', rust: 'seed' },
          color: { kind: 'string', rust: 'color' },
          size: { kind: 'enum', rust: 'size', enum: 'MeshTileSize', enumPath: 'ui::mesh_tile', values: MESH_TILE_SIZES },
          className: CLASS,
        },
        children: false,
      },
      MeshTileSize: { kind: 'enum-type', rust: 'MeshTileSize' },
    },
  },
  // The button that plays a demonstration again once it ends.
  '@/registry/ndeko/ui/replay-button': {
    item: 'replay-button',
    path: 'ui::replay_button',
    exports: {
      ReplayButton: {
        kind: 'component',
        rust: 'ReplayButton',
        props: {
          isShown: { kind: 'bool', rust: 'is_shown' },
          onReplay: { kind: 'event', leptos: 'on_replay', dioxus: 'on_replay', event: 'value' },
          label: { kind: 'string', rust: 'label' },
        },
        children: false,
      },
    },
  },
  '@/registry/ndeko/ui/otp-field': {
    item: 'otp-field',
    path: 'ui::otp_field',
    exports: {
      OTPField: {
        kind: 'component',
        rust: 'OtpField',
        props: {
          length: { kind: 'number', rust: 'length', number: 'usize', required: true },
          className: CLASS,
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      OTPFieldInput: {
        kind: 'component',
        rust: 'OtpFieldInput',
        props: {
          className: CLASS,
          'aria-label': { kind: 'string', rust: 'aria_label' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: false,
      },
      OTPFieldSeparator: {
        kind: 'component',
        rust: 'OtpFieldSeparator',
        props: { className: CLASS },
        attributes: GLOBAL_ATTRIBUTES,
        children: false,
      },
    },
  },
  '@/registry/ndeko/ui/stepper': {
    item: 'stepper',
    path: 'ui::stepper',
    exports: {
      Stepper: {
        kind: 'component',
        rust: 'Stepper',
        context: true,
        props: {
          defaultValue: { kind: 'number', rust: 'default_value', number: 'usize' },
          value: { kind: 'number', rust: 'value', number: 'usize' },
          onValueChange: {
            kind: 'event',
            leptos: 'on_value_change',
            dioxus: 'on_value_change',
            event: 'value',
            value: 'usize',
          },
          orientation: {
            kind: 'enum',
            rust: 'orientation',
            enum: 'StepperOrientation',
            values: { horizontal: 'Horizontal', vertical: 'Vertical' },
          },
          className: CLASS,
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      StepperItem: {
        kind: 'component',
        rust: 'StepperItem',
        context: true,
        props: {
          step: { kind: 'number', rust: 'step', number: 'usize', required: true },
          completed: { kind: 'bool', rust: 'completed' },
          disabled: { kind: 'bool', rust: 'disabled' },
          loading: { kind: 'bool', rust: 'loading' },
          className: CLASS,
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      StepperTrigger: {
        kind: 'component',
        rust: 'StepperTrigger',
        props: { className: CLASS },
        attributes: { ...GLOBAL_ATTRIBUTES, dioxusExtra: 'button' },
        children: true,
      },
      StepperIndicator: plainPart('StepperIndicator'),
      StepperTitle: plainPart('StepperTitle'),
      StepperDescription: plainPart('StepperDescription'),
      StepperSeparator: { ...plainPart('StepperSeparator'), children: false },
    },
  },
  '@/registry/ndeko/ui/label': {
    item: 'label',
    path: 'ui::label',
    exports: {
      Label: {
        kind: 'component',
        rust: 'Label',
        props: { className: CLASS },
        attributes: { ...GLOBAL_ATTRIBUTES, elementProps: ['htmlFor'] },
        children: true,
      },
      LABEL_RECIPE: { kind: 'const', rust: 'LABEL_RECIPE', type: 'str' },
    },
  },
  '@/registry/ndeko/ui/checkbox': {
    item: 'checkbox',
    path: 'ui::checkbox',
    exports: {
      Checkbox: {
        kind: 'component',
        rust: 'Checkbox',
        props: {
          className: CLASS,
          id: { kind: 'string', rust: 'id' },
          checked: { kind: 'bool', rust: 'checked' },
          defaultChecked: { kind: 'bool', rust: 'default_checked' },
          indeterminate: { kind: 'bool', rust: 'indeterminate' },
          disabled: { kind: 'bool', rust: 'disabled' },
          readOnly: { kind: 'bool', rust: 'read_only' },
          required: { kind: 'bool', rust: 'required' },
          name: { kind: 'string', rust: 'name' },
          value: { kind: 'string', rust: 'value' },
          onCheckedChange: {
            kind: 'event',
            leptos: 'on_checked_change',
            dioxus: 'on_checked_change',
            event: 'value',
            value: 'bool',
          },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: false,
      },
    },
  },
  '@/registry/ndeko/ui/radio-group': {
    item: 'radio-group',
    path: 'ui::radio_group',
    exports: {
      RadioGroup: {
        kind: 'component',
        rust: 'RadioGroup',
        context: true,
        props: {
          className: CLASS,
          value: { kind: 'string', rust: 'value' },
          defaultValue: { kind: 'string', rust: 'default_value' },
          disabled: { kind: 'bool', rust: 'disabled' },
          readOnly: { kind: 'bool', rust: 'read_only' },
          required: { kind: 'bool', rust: 'required' },
          name: { kind: 'string', rust: 'name' },
          onValueChange: {
            kind: 'event',
            leptos: 'on_value_change',
            dioxus: 'on_value_change',
            event: 'value',
            value: 'String',
          },
          onMouseLeave: { kind: 'event', leptos: 'on_mouse_leave', dioxus: 'onmouseleave', event: 'MouseEvent' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      RadioGroupItem: {
        kind: 'component',
        rust: 'RadioGroupItem',
        props: {
          value: { kind: 'string', rust: 'value' },
          className: CLASS,
          id: { kind: 'string', rust: 'id' },
          disabled: { kind: 'bool', rust: 'disabled' },
          readOnly: { kind: 'bool', rust: 'read_only' },
          required: { kind: 'bool', rust: 'required' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: false,
      },
    },
  },
  '@/registry/ndeko/ui/switch': {
    item: 'switch',
    path: 'ui::switch',
    exports: {
      Switch: {
        kind: 'component',
        rust: 'Switch',
        props: {
          className: CLASS,
          id: { kind: 'string', rust: 'id' },
          checked: { kind: 'bool', rust: 'checked' },
          defaultChecked: { kind: 'bool', rust: 'default_checked' },
          disabled: { kind: 'bool', rust: 'disabled' },
          readOnly: { kind: 'bool', rust: 'read_only' },
          required: { kind: 'bool', rust: 'required' },
          name: { kind: 'string', rust: 'name' },
          value: { kind: 'string', rust: 'value' },
          onCheckedChange: {
            kind: 'event',
            leptos: 'on_checked_change',
            dioxus: 'on_checked_change',
            event: 'value',
            value: 'bool',
          },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: false,
      },
    },
  },
  '@/registry/ndeko/ui/tabs': {
    item: 'tabs',
    path: 'ui::tabs',
    exports: {
      Tabs: {
        kind: 'component',
        rust: 'Tabs',
        context: true,
        props: TABS_ROOT_PROPS,
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      TabsList: {
        kind: 'component',
        rust: 'TabsList',
        context: true,
        props: {
          variant: {
            kind: 'enum',
            rust: 'variant',
            enum: 'TabsListVariant',
            values: { underline: 'Underline', segmented: 'Segmented' },
          },
          activateOnFocus: { kind: 'bool', rust: 'activate_on_focus' },
          loopFocus: { kind: 'bool', rust: 'loop_focus' },
          className: CLASS,
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      TabsTab: tabsTab(),
      TabsTrigger: tabsTab(),
      TabsPanel: tabsPanel(),
      TabsContent: tabsPanel(),
    },
  },
  '@/registry/ndeko/ui/field': {
    item: 'field',
    path: 'ui::field',
    exports: {
      Field: {
        kind: 'component',
        rust: 'Field',
        context: true,
        props: {
          className: CLASS,
          disabled: { kind: 'bool', rust: 'disabled' },
          invalid: { kind: 'bool', rust: 'invalid' },
          validationMode: {
            kind: 'enum',
            rust: 'validation_mode',
            enum: 'ValidationMode',
            values: { onSubmit: 'OnSubmit', onBlur: 'OnBlur', onChange: 'OnChange' },
          },
          validationDebounceTime: { kind: 'number', rust: 'validation_debounce_time', number: 'u32' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      FieldLabel: fieldPart('FieldLabel'),
      FieldDescription: fieldPart('FieldDescription'),
      FieldError: {
        ...fieldPart('FieldError'),
        childrenFn: true,
        props: {
          className: CLASS,
          id: { kind: 'string', rust: 'id' },
          match: {
            kind: 'enum',
            rust: 'matching',
            enum: 'ErrorMatch',
            present: 'Always',
            values: { valid: 'Valid' },
          },
        },
      },
    },
  },
  '@base-ui/react/accordion': {
    item: 'accordion',
    crate: true,
    exports: {
      Accordion: {
        kind: 'namespace',
        parts: {
          Header: {
            kind: 'component',
            rust: 'AccordionHeaderPrimitive',
            crateUse: 'accordion::AccordionHeader as AccordionHeaderPrimitive',
            props: { className: CLASS },
            attributes: GLOBAL_ATTRIBUTES,
            children: true,
          },
          Trigger: {
            kind: 'component',
            rust: 'AccordionTriggerPrimitive',
            crateUse: 'accordion::AccordionTrigger as AccordionTriggerPrimitive',
            props: {
              className: CLASS,
              disabled: { kind: 'bool', rust: 'disabled' },
              id: { kind: 'string', rust: 'id' },
            },
            attributes: GLOBAL_ATTRIBUTES,
            children: true,
          },
        },
      },
    },
  },
  '@base-ui/react/tabs': {
    item: 'tabs',
    crate: true,
    exports: {
      Tabs: {
        kind: 'namespace',
        parts: {
          Root: {
            kind: 'component',
            rust: 'TabsPrimitive',
            crateUse: 'tabs::Tabs as TabsPrimitive',
            context: true,
            props: TABS_ROOT_PROPS,
            attributes: GLOBAL_ATTRIBUTES,
            children: true,
          },
          Tab: { ...tabsTab(), rust: 'TabsTabPrimitive', crateUse: 'tabs::TabsTab as TabsTabPrimitive' },
          List: {
            kind: 'component',
            rust: 'TabsListPrimitive',
            crateUse: 'tabs::TabsList as TabsListPrimitive',
            context: true,
            props: {
              activateOnFocus: { kind: 'bool', rust: 'activate_on_focus' },
              loopFocus: { kind: 'bool', rust: 'loop_focus' },
              className: CLASS,
            },
            attributes: GLOBAL_ATTRIBUTES,
            children: true,
          },
          Indicator: {
            kind: 'component',
            rust: 'TabsIndicatorPrimitive',
            crateUse: 'tabs::TabsIndicator as TabsIndicatorPrimitive',
            props: { className: CLASS },
            attributes: GLOBAL_ATTRIBUTES,
            children: false,
          },
        },
      },
    },
  },
  // Base UI's menu link, drawn inside a dropdown menu's content.
  '@base-ui/react/menu': {
    item: 'dropdown-menu',
    crate: true,
    exports: {
      Menu: {
        kind: 'namespace',
        parts: {
          LinkItem: {
            kind: 'component',
            rust: 'MenuLinkItem',
            crateUse: 'menu::MenuLinkItem',
            props: {
              className: CLASS,
              href: { kind: 'string', rust: 'href' },
              closeOnClick: { kind: 'bool', rust: 'close_on_click' },
              label: { kind: 'string', rust: 'label' },
            },
            attributes: GLOBAL_ATTRIBUTES,
            children: true,
          },
        },
      },
    },
  },
  // Base UI's bare input, inside a group the item draws around it.
  '@base-ui/react/input': {
    item: 'input',
    crate: true,
    exports: {
      Input: {
        kind: 'component',
        rust: 'InputPrimitive',
        crateUse: 'input::Input as InputPrimitive',
        props: {
          className: CLASS,
          id: { kind: 'string', rust: 'id' },
          disabled: { kind: 'bool', rust: 'disabled' },
          defaultValue: { kind: 'string', rust: 'default_value' },
          value: { kind: 'string', rust: 'value' },
          onChange: {
            kind: 'event',
            leptos: 'on_value_change',
            dioxus: 'on_value_change',
            event: 'change',
            value: 'String',
          },
        },
        attributes: {
          ...GLOBAL_ATTRIBUTES,
          dioxusExtra: 'input',
          elementProps: ['type', 'inputMode', 'readOnly', 'required', 'autoComplete'],
        },
        children: false,
      },
    },
  },
  // Base UI's switch drawn by an item with its own track and thumb.
  '@base-ui/react/switch': {
    item: 'switch',
    crate: true,
    exports: {
      Switch: {
        kind: 'namespace',
        parts: {
          Root: {
            kind: 'component',
            rust: 'SwitchRootPrimitive',
            crateUse: 'switch::Switch as SwitchRootPrimitive',
            context: true,
            props: {
              className: CLASS,
              id: { kind: 'string', rust: 'id' },
              checked: { kind: 'bool', rust: 'checked' },
              defaultChecked: { kind: 'bool', rust: 'default_checked' },
              disabled: { kind: 'bool', rust: 'disabled' },
              readOnly: { kind: 'bool', rust: 'read_only' },
              required: { kind: 'bool', rust: 'required' },
              name: { kind: 'string', rust: 'name' },
              value: { kind: 'string', rust: 'value' },
              onCheckedChange: {
                kind: 'event',
                leptos: 'on_checked_change',
                dioxus: 'on_checked_change',
                event: 'value',
                value: 'bool',
              },
            },
            attributes: GLOBAL_ATTRIBUTES,
            children: true,
          },
          Thumb: {
            kind: 'component',
            rust: 'SwitchThumbPrimitive',
            crateUse: 'switch::SwitchThumb as SwitchThumbPrimitive',
            props: { className: CLASS },
            attributes: GLOBAL_ATTRIBUTES,
            children: false,
          },
        },
      },
    },
  },
  '@/registry/ndeko/ui/progress': {
    item: 'progress',
    path: 'ui::progress',
    exports: {
      Progress: {
        kind: 'component',
        rust: 'Progress',
        props: {
          className: CLASS,
          value: { kind: 'number', rust: 'value', number: 'f64' },
          min: { kind: 'number', rust: 'min', number: 'f64' },
          max: { kind: 'number', rust: 'max', number: 'f64' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      ProgressLabel: plainPart('ProgressLabel'),
      ProgressValue: { ...plainPart('ProgressValue'), children: false },
    },
  },
  '@/registry/ndeko/ui/pagination': {
    item: 'pagination',
    path: 'ui::pagination',
    exports: {
      Pagination: {
        kind: 'component',
        rust: 'Pagination',
        props: { className: CLASS, 'aria-label': { kind: 'string', rust: 'aria_label' } },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      PaginationContent: plainPart('PaginationContent'),
      PaginationItem: { ...plainPart('PaginationItem'), props: {} },
      PaginationLink: paginationLink('PaginationLink', true),
      PaginationPrevious: paginationLink('PaginationPrevious', false),
      PaginationNext: paginationLink('PaginationNext', false),
      PaginationEllipsis: { ...plainPart('PaginationEllipsis'), children: false },
    },
  },
  // The styled dialog: Base UI's parts behind ndekoui's look. The trigger
  // takes a button's look as its class, as the alert dialog's does.
  '@/registry/ndeko/ui/dialog': {
    item: 'dialog',
    path: 'ui::dialog',
    exports: {
      Dialog: {
        kind: 'component',
        rust: 'Dialog',
        context: true,
        props: {
          open: { kind: 'bool', rust: 'open' },
          defaultOpen: { kind: 'bool', rust: 'default_open' },
          onOpenChange: {
            kind: 'event',
            leptos: 'on_open_change',
            dioxus: 'on_open_change',
            event: 'value',
            value: 'bool',
          },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      DialogTrigger: {
        kind: 'component',
        rust: 'DialogTrigger',
        props: {
          className: CLASS,
          disabled: { kind: 'bool', rust: 'disabled' },
          render: { kind: 'render-button', rust: 'class' },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      DialogClose: {
        kind: 'component',
        rust: 'DialogClose',
        props: {
          className: CLASS,
          disabled: { kind: 'bool', rust: 'disabled' },
          render: { kind: 'render-button', rust: 'class' },
          onClick: { kind: 'event', leptos: 'on_click', dioxus: 'onclick', event: 'MouseEvent' },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      DialogContent: {
        kind: 'component',
        rust: 'DialogContent',
        props: {
          className: CLASS,
          contentClassName: { kind: 'string', rust: 'content_class' },
          showCloseButton: { kind: 'bool', rust: 'show_close_button' },
          closeLabel: { kind: 'string', rust: 'close_label' },
          animateSize: { kind: 'bool', rust: 'animate_size' },
          instant: { kind: 'bool', rust: 'instant' },
        },
        attributes: { leptos: 'none' },
        children: true,
        childrenFn: true,
      },
      DialogHeader: alertDialogPart('DialogHeader'),
      DialogFooter: alertDialogPart('DialogFooter'),
      DialogTitle: alertDialogPart('DialogTitle'),
      DialogDescription: {
        ...alertDialogPart('DialogDescription'),
        props: {
          className: CLASS,
          render: {
            kind: 'render-tag',
            rust: 'element',
            enum: 'DescriptionElement',
            tags: { div: 'Div' },
          },
        },
      },
    },
  },
  // A dialog that slides in from an edge: the dialog's parts, with the
  // content's side.
  '@/registry/ndeko/ui/sheet': {
    item: 'sheet',
    path: 'ui::sheet',
    exports: {
      Sheet: {
        kind: 'component',
        rust: 'Sheet',
        context: true,
        props: {
          open: { kind: 'bool', rust: 'open' },
          defaultOpen: { kind: 'bool', rust: 'default_open' },
          onOpenChange: {
            kind: 'event',
            leptos: 'on_open_change',
            dioxus: 'on_open_change',
            event: 'value',
            value: 'bool',
          },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      SheetTrigger: {
        kind: 'component',
        rust: 'SheetTrigger',
        props: {
          className: CLASS,
          disabled: { kind: 'bool', rust: 'disabled' },
          render: { kind: 'render-button', rust: 'class' },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      SheetClose: {
        kind: 'component',
        rust: 'SheetClose',
        props: {
          className: CLASS,
          disabled: { kind: 'bool', rust: 'disabled' },
          render: { kind: 'render-button', rust: 'class' },
          onClick: { kind: 'event', leptos: 'on_click', dioxus: 'onclick', event: 'MouseEvent' },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      SheetContent: {
        kind: 'component',
        rust: 'SheetContent',
        props: {
          className: CLASS,
          side: {
            kind: 'enum',
            rust: 'side',
            enum: 'SheetSide',
            values: { right: 'Right', left: 'Left', top: 'Top', bottom: 'Bottom' },
          },
          showCloseButton: { kind: 'bool', rust: 'show_close_button' },
          closeLabel: { kind: 'string', rust: 'close_label' },
        },
        attributes: { leptos: 'none' },
        children: true,
        childrenFn: true,
      },
      SheetHeader: alertDialogPart('SheetHeader'),
      SheetFooter: alertDialogPart('SheetFooter'),
      SheetTitle: alertDialogPart('SheetTitle'),
      SheetDescription: alertDialogPart('SheetDescription'),
    },
  },
  '@/registry/ndeko/ui/dropdown-menu': {
    item: 'dropdown-menu',
    path: 'ui::dropdown_menu',
    exports: {
      DropdownMenu: {
        kind: 'component',
        rust: 'DropdownMenu',
        context: true,
        props: {
          open: { kind: 'bool', rust: 'open' },
          defaultOpen: { kind: 'bool', rust: 'default_open' },
          onOpenChange: {
            kind: 'event',
            leptos: 'on_open_change',
            dioxus: 'on_open_change',
            event: 'value',
            value: 'bool',
          },
          modal: { kind: 'bool', rust: 'modal' },
          disabled: { kind: 'bool', rust: 'disabled' },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      DropdownMenuTrigger: {
        kind: 'component',
        rust: 'DropdownMenuTrigger',
        props: {
          className: CLASS,
          disabled: { kind: 'bool', rust: 'disabled' },
          render: { kind: 'render-button', rust: 'class' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
        childrenFn: true,
      },
      DropdownMenuContent: {
        kind: 'component',
        rust: 'DropdownMenuContent',
        props: {
          className: CLASS,
          side: MENU_SIDE,
          sideOffset: { kind: 'number', rust: 'side_offset', number: 'f64' },
          align: MENU_ALIGN,
          alignOffset: { kind: 'number', rust: 'align_offset', number: 'f64' },
        },
        attributes: { leptos: 'none' },
        childrenFn: true,
      },
      DropdownMenuGroup: {
        kind: 'component',
        rust: 'DropdownMenuGroup',
        context: true,
        props: {},
        attributes: { leptos: 'none' },
        children: true,
      },
      DropdownMenuLabel: menuInsetPart('DropdownMenuLabel'),
      DropdownMenuGroupLabel: alertDialogPart('DropdownMenuGroupLabel'),
      DropdownMenuItem: {
        kind: 'component',
        rust: 'DropdownMenuItem',
        props: {
          className: CLASS,
          inset: { kind: 'bool', rust: 'inset' },
          variant: {
            kind: 'enum',
            rust: 'variant',
            enum: 'DropdownMenuItemVariant',
            values: { default: 'Default', destructive: 'Destructive' },
          },
          disabled: { kind: 'bool', rust: 'disabled' },
          closeOnClick: { kind: 'bool', rust: 'close_on_click' },
          onClick: { kind: 'event', leptos: 'on_click', dioxus: 'onclick', event: 'MouseEvent' },
          label: { kind: 'string', rust: 'label' },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      DropdownMenuCheckboxItem: {
        kind: 'component',
        rust: 'DropdownMenuCheckboxItem',
        props: {
          className: CLASS,
          checked: { kind: 'bool', rust: 'checked' },
          defaultChecked: { kind: 'bool', rust: 'default_checked' },
          onCheckedChange: {
            kind: 'event',
            leptos: 'on_checked_change',
            dioxus: 'on_checked_change',
            event: 'value',
            value: 'bool',
          },
          disabled: { kind: 'bool', rust: 'disabled' },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      DropdownMenuRadioGroup: {
        kind: 'component',
        rust: 'DropdownMenuRadioGroup',
        context: true,
        props: {
          value: { kind: 'string', rust: 'value' },
          defaultValue: { kind: 'string', rust: 'default_value' },
          onValueChange: {
            kind: 'event',
            leptos: 'on_value_change',
            dioxus: 'on_value_change',
            event: 'value',
            value: 'String',
          },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      DropdownMenuRadioItem: {
        kind: 'component',
        rust: 'DropdownMenuRadioItem',
        props: {
          value: { kind: 'string', rust: 'value' },
          className: CLASS,
          disabled: { kind: 'bool', rust: 'disabled' },
          closeOnClick: { kind: 'bool', rust: 'close_on_click' },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      DropdownMenuSeparator: {
        kind: 'component',
        rust: 'DropdownMenuSeparator',
        props: { className: CLASS },
        attributes: { leptos: 'none' },
        children: false,
      },
      DropdownMenuShortcut: alertDialogPart('DropdownMenuShortcut'),
      DropdownMenuSub: {
        kind: 'component',
        rust: 'DropdownMenuSub',
        context: true,
        props: {
          open: { kind: 'bool', rust: 'open' },
          defaultOpen: { kind: 'bool', rust: 'default_open' },
          onOpenChange: {
            kind: 'event',
            leptos: 'on_open_change',
            dioxus: 'on_open_change',
            event: 'value',
            value: 'bool',
          },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      DropdownMenuSubTrigger: {
        ...menuInsetPart('DropdownMenuSubTrigger'),
        props: {
          className: CLASS,
          inset: { kind: 'bool', rust: 'inset' },
          disabled: { kind: 'bool', rust: 'disabled' },
        },
      },
      DropdownMenuSubContent: {
        kind: 'component',
        rust: 'DropdownMenuSubContent',
        props: {
          className: CLASS,
          sideOffset: { kind: 'number', rust: 'side_offset', number: 'f64' },
          alignOffset: { kind: 'number', rust: 'align_offset', number: 'f64' },
        },
        attributes: { leptos: 'none' },
        childrenFn: true,
      },
    },
  },
  // A timeline of numbered steps, each done once the timeline reaches it.
  // `value`, `onValueChange` and `orientation` have no row yet.
  '@/registry/ndeko/ui/timeline': {
    item: 'timeline',
    path: 'ui::timeline',
    exports: {
      Timeline: {
        kind: 'component',
        rust: 'Timeline',
        context: true,
        props: {
          defaultValue: { kind: 'number', rust: 'default_value', number: 'u32' },
          className: CLASS,
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      TimelineItem: {
        kind: 'component',
        rust: 'TimelineItem',
        context: true,
        props: {
          step: { kind: 'number', rust: 'step', number: 'u32', required: true },
          className: CLASS,
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      TimelineHeader: plainPart('TimelineHeader'),
      TimelineContent: plainPart('TimelineContent'),
      TimelineDate: plainPart('TimelineDate'),
      TimelineTitle: plainPart('TimelineTitle'),
      TimelineIndicator: plainPart('TimelineIndicator'),
      TimelineSeparator: { ...plainPart('TimelineSeparator'), children: false },
    },
  },
  // Lets the live durations inside it tick only while it is on screen.
  '@/registry/ndeko/ui/live-duration': {
    item: 'live-duration',
    path: 'ui::live_duration',
    exports: {
      ClockGate: {
        kind: 'component',
        rust: 'ClockGate',
        props: { isActive: { kind: 'bool', rust: 'is_active' } },
        attributes: { leptos: 'none' },
        children: true,
      },
    },
  },
  '@/registry/ndeko/ui/streamed-text': {
    item: 'streamed-text',
    path: 'ui::streamed_text',
    exports: {
      StreamedInk: {
        kind: 'component',
        rust: 'StreamedInk',
        props: {
          text: { kind: 'string', rust: 'text' },
          isStreaming: { kind: 'bool', rust: 'is_streaming' },
          wordMs: { kind: 'number', rust: 'word_ms', number: 'u32' },
        },
        attributes: { leptos: 'none' },
        children: false,
      },
    },
  },
  '@/registry/ndeko/ui/live-region': {
    item: 'live-region',
    path: 'ui::live_region',
    exports: {
      LiveRegion: {
        kind: 'component',
        rust: 'LiveRegion',
        props: { message: { kind: 'string', rust: 'message' } },
        attributes: { leptos: 'none' },
        children: false,
      },
    },
  },
  // Motion's shared curves and transitions. The `…Of` helpers that pick a
  // transition by reduced motion have no row yet.
  // `seriesColorOf` and the formats of an agent run. `SeriesSlot` is the
  // number union `1 | 2 | 3 | 4 | 5`, whose numbers name its variants.
  '@/registry/ndeko/lib/agent-run': {
    item: 'agent-run',
    path: 'lib::agent_run',
    enums: [
      ['SeriesSlot', { name: 'SeriesSlot', variants: { 1: 'One', 2: 'Two', 3: 'Three', 4: 'Four', 5: 'Five' } }],
      ['CallStatus', { name: 'CallStatus', variants: CALL_STATUSES }],
    ],
    exports: {
      SeriesSlot: { kind: 'enum-type', rust: 'SeriesSlot' },
      CallStatus: { kind: 'enum-type', rust: 'CallStatus' },
      seriesColorOf: { kind: 'lib-fn', rust: 'series_color_of', params: ['enum:SeriesSlot'], returns: 'str' },
      formatTokens: { kind: 'lib-fn', rust: 'format_tokens', params: ['f64'], returns: 'String' },
      formatCost: { kind: 'lib-fn', rust: 'format_cost', params: ['f64'], returns: 'String' },
      formatDuration: { kind: 'lib-fn', rust: 'format_duration', params: ['f64'], returns: 'String' },
    },
  },
  // A select with the labels of its values. `value` and `onValueChange`
  // have no row yet.
  '@/registry/ndeko/ui/select': {
    item: 'select',
    path: 'ui::select',
    exports: {
      Select: {
        kind: 'component',
        rust: 'Select',
        context: true,
        props: {
          items: { kind: 'item-labels', rust: 'items' },
          value: { kind: 'optional-text', rust: 'value' },
          onValueChange: {
            kind: 'event',
            leptos: 'on_value_change',
            dioxus: 'on_value_change',
            event: 'value',
            value: 'option:String',
          },
          defaultValue: { kind: 'string', rust: 'default_value' },
          defaultOpen: { kind: 'bool', rust: 'default_open' },
          name: { kind: 'string', rust: 'name' },
          disabled: { kind: 'bool', rust: 'disabled' },
          readOnly: { kind: 'bool', rust: 'read_only' },
          required: { kind: 'bool', rust: 'required' },
          modal: { kind: 'bool', rust: 'modal' },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      SelectTrigger: {
        kind: 'component',
        rust: 'SelectTrigger',
        props: {
          className: CLASS,
          size: { kind: 'enum', rust: 'size', enum: 'ControlSize', enumPath: 'lib::recipes', values: CONTROL_SIZES },
          disabled: { kind: 'bool', rust: 'disabled' },
          id: { kind: 'string', rust: 'id' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      SelectValue: {
        kind: 'component',
        rust: 'SelectValue',
        props: { className: CLASS, placeholder: { kind: 'string', rust: 'placeholder' } },
        attributes: { leptos: 'none' },
        children: false,
      },
      SelectContent: {
        kind: 'component',
        rust: 'SelectContent',
        props: {
          className: CLASS,
          side: MENU_SIDE,
          sideOffset: { kind: 'number', rust: 'side_offset', number: 'f64' },
          align: MENU_ALIGN,
        },
        attributes: { leptos: 'none' },
        childrenFn: true,
      },
      SelectItem: {
        kind: 'component',
        rust: 'SelectItem',
        props: {
          value: { kind: 'string', rust: 'value', required: true },
          className: CLASS,
          disabled: { kind: 'bool', rust: 'disabled' },
          label: { kind: 'string', rust: 'label' },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      SelectGroup: {
        kind: 'component',
        rust: 'SelectGroup',
        context: true,
        props: {},
        attributes: { leptos: 'none' },
        children: true,
      },
      SelectLabel: alertDialogPart('SelectLabel'),
      SelectSeparator: {
        kind: 'component',
        rust: 'SelectSeparator',
        props: { className: CLASS },
        attributes: { leptos: 'none' },
        children: false,
      },
    },
  },
  // A field that filters a list of labelled values. The list draws its
  // items with the function the item gives it as its only child, which
  // takes each item as an `ItemLabel`. `value`, `onValueChange`, the chips
  // and `ComboboxValue` have no row yet.
  '@/registry/ndeko/ui/combobox': {
    item: 'combobox',
    path: 'ui::combobox',
    structs: [['ItemLabel', ITEM_LABEL_FIELDS]],
    exports: {
      Combobox: {
        kind: 'component',
        rust: 'Combobox',
        context: true,
        props: {
          items: { kind: 'item-labels', rust: 'items' },
          multiple: { kind: 'bool', rust: 'multiple' },
          disabled: { kind: 'bool', rust: 'disabled' },
          name: { kind: 'string', rust: 'name' },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      ComboboxSelectTrigger: {
        kind: 'component',
        rust: 'ComboboxSelectTrigger',
        props: {
          className: CLASS,
          size: { kind: 'enum', rust: 'size', enum: 'ControlSize', enumPath: 'lib::recipes', values: CONTROL_SIZES },
          placeholder: { kind: 'string', rust: 'placeholder' },
          disabled: { kind: 'bool', rust: 'disabled' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      ComboboxContent: {
        kind: 'component',
        rust: 'ComboboxContent',
        props: {
          className: CLASS,
          sideOffset: { kind: 'number', rust: 'side_offset', number: 'f64' },
          alignOffset: { kind: 'number', rust: 'align_offset', number: 'f64' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        childrenFn: true,
      },
      ComboboxInput: {
        kind: 'component',
        rust: 'ComboboxInput',
        props: { className: CLASS, disabled: { kind: 'bool', rust: 'disabled' } },
        attributes: { ...GLOBAL_ATTRIBUTES, dioxusQuoted: ['placeholder'] },
        children: false,
      },
      ComboboxEmpty: { ...plainPart('ComboboxEmpty'), childrenFn: true },
      ComboboxList: {
        kind: 'component',
        rust: 'ComboboxList',
        eachChild: { rust: 'each', struct: 'ItemLabel' },
        props: { className: CLASS },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      ComboboxItem: {
        kind: 'component',
        rust: 'ComboboxItem',
        props: {
          value: { kind: 'item-value', rust: 'value', field: 'value', required: true },
          className: CLASS,
          disabled: { kind: 'bool', rust: 'disabled' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        childrenFn: true,
      },
    },
  },
  // A popover opened by its trigger. `onOpenChange` has no row yet.
  '@/registry/ndeko/ui/popover': {
    item: 'popover',
    path: 'ui::popover',
    exports: {
      Popover: {
        kind: 'component',
        rust: 'Popover',
        context: true,
        props: {
          defaultOpen: { kind: 'bool', rust: 'default_open' },
          onOpenChangeComplete: {
            kind: 'event',
            leptos: 'on_open_change_complete',
            dioxus: 'on_open_change_complete',
            event: 'change',
            value: 'bool',
          },
        },
        attributes: { leptos: 'none' },
        children: true,
      },
      PopoverTrigger: {
        kind: 'component',
        rust: 'PopoverTrigger',
        props: {
          className: CLASS,
          disabled: { kind: 'bool', rust: 'disabled' },
          render: { kind: 'render-button', rust: 'class' },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: true,
      },
      PopoverContent: {
        kind: 'component',
        rust: 'PopoverContent',
        props: {
          className: CLASS,
          side: { ...MENU_SIDE, enumCrate: undefined },
          sideOffset: { kind: 'number', rust: 'side_offset', number: 'f64' },
          align: { ...MENU_ALIGN, enumCrate: undefined },
          alignOffset: { kind: 'number', rust: 'align_offset', number: 'f64' },
          glide: { kind: 'bool', rust: 'glide' },
        },
        attributes: { leptos: 'none' },
        childrenFn: true,
      },
      PopoverTitle: alertDialogPart('PopoverTitle'),
      PopoverDescription: alertDialogPart('PopoverDescription'),
      PopoverClose: {
        kind: 'component',
        rust: 'PopoverClose',
        props: { className: CLASS, render: { kind: 'render-button', rust: 'class' } },
        attributes: { leptos: 'none' },
        children: true,
      },
    },
  },
  // A slider with its literal values: `value`, `onValueChange` and
  // `thumbContent` have no row yet.
  '@/registry/ndeko/ui/slider': {
    item: 'slider',
    path: 'ui::slider',
    exports: {
      Slider: {
        kind: 'component',
        rust: 'Slider',
        props: {
          className: CLASS,
          thumbClassName: { kind: 'string', rust: 'thumb_class' },
          defaultValue: { kind: 'numbers', rust: 'default_value', single: true },
          value: { kind: 'hook-signal', rust: 'value', type: 'vec:f64' },
          onValueChange: { kind: 'event', leptos: 'on_value_change', dioxus: 'on_value_change', event: 'change', value: 'vec:f64' },
          thumbLabels: { kind: 'texts', rust: 'thumb_labels' },
          min: { kind: 'number', rust: 'min', number: 'f64' },
          max: { kind: 'number', rust: 'max', number: 'f64' },
          step: { kind: 'number', rust: 'step', number: 'f64' },
          largeStep: { kind: 'number', rust: 'large_step', number: 'f64' },
          minStepsBetweenValues: { kind: 'number', rust: 'min_steps_between_values', number: 'f64' },
          disabled: { kind: 'bool', rust: 'disabled' },
          format: { kind: 'number-format-options', rust: 'format' },
          orientation: {
            kind: 'enum',
            rust: 'orientation',
            enum: 'Orientation',
            enumCrate: true,
            values: { horizontal: 'Horizontal', vertical: 'Vertical' },
          },
        },
        attributes: GLOBAL_ATTRIBUTES,
        children: false,
      },
    },
  },
  // A piece's own demonstration: the classes of a pressed control (empty at
  // rest, where React gives `undefined` to `cn`) and what a live region says.
  // `usePress`, `hiddenIf`, `prefixesOf`, `keyDelayOf`, `hold` and
  // `PRESS_LEAD_MS` have no row yet: they go with a session or autoplay.
  // Counted nouns and words of a phrase. A plural left out is `None`.
  '@/registry/ndeko/lib/words': {
    item: 'words',
    path: 'lib::words',
    exports: {
      nounOf: { kind: 'lib-fn', rust: 'noun_of', params: ['usize', 'str', 'option:str'], returns: 'String' },
      countOf: { kind: 'lib-fn', rust: 'count_of', params: ['usize', 'str', 'option:str'], returns: 'String' },
      wordsOf: { kind: 'lib-fn', rust: 'words_of', params: ['str'], returns: 'vec:String' },
      leadingSpaceOf: { kind: 'lib-fn', rust: 'leading_space_of', params: ['usize'], returns: 'str' },
    },
  },
  '@/registry/ndeko/lib/demonstration': {
    item: 'demonstration',
    path: 'lib::demonstration',
    exports: {
      pressedSolidOf: { kind: 'lib-fn', rust: 'pressed_solid_of', params: ['bool'], returns: 'str' },
      pressedQuietOf: { kind: 'lib-fn', rust: 'pressed_quiet_of', params: ['bool'], returns: 'str' },
      spokenUnless: { kind: 'lib-fn', rust: 'spoken_unless', params: ['bool', 'str'], returns: 'str', lends: 1 },
      PRESS_LEAD_MS: { kind: 'const', rust: 'PRESS_LEAD_MS', type: 'u64' },
      keyDelayOf: { kind: 'lib-fn', rust: 'key_delay_of', params: ['usize', 'u64', 'u64'], returns: 'u64' },
      prefixesOf: { kind: 'lib-fn', rust: 'prefixes_of', params: ['str'], returns: 'vec:String' },
      usePress: { kind: 'press-hook' },
    },
  },
  '@/registry/ndeko/lib/motion-presets': {
    item: 'motion-presets',
    path: 'lib::motion_presets',
    exports: {
      EASE_OUT_STRONG: { kind: 'const', rust: 'EASE_OUT_STRONG', type: 'CubicBezier' },
      EASE_IN_OUT_STRONG: { kind: 'const', rust: 'EASE_IN_OUT_STRONG', type: 'CubicBezier' },
      SPRING: { kind: 'const', rust: 'SPRING', type: 'Transition', delay: '0.0' },
      SLOW_SPRING: { kind: 'const', rust: 'SLOW_SPRING', type: 'Transition', delay: '0.0' },
      INSTANT: { kind: 'const', rust: 'INSTANT', type: 'Transition', delay: '0.0' },
      FADE: { kind: 'const', rust: 'FADE', type: 'Transition', delay: '0.0' },
      springOf: { kind: 'lib-fn', rust: 'spring_of', params: ['bool'], returns: 'Transition' },
      slowSpringOf: { kind: 'lib-fn', rust: 'slow_spring_of', params: ['bool'], returns: 'Transition' },
      rowPresenceOf: { kind: 'lib-fn', rust: 'row_presence_of', params: ['bool'], returns: 'PresenceMotion' },
      risePresenceOf: { kind: 'lib-fn', rust: 'rise_presence_of', params: ['bool'], returns: 'PresenceMotion' },
      fadePresence: { kind: 'lib-fn', rust: 'fade_presence', params: [], returns: 'PresenceMotion' },
    },
  },
  '@/registry/ndeko/lib/utils': {
    item: 'utils',
    crate: true,
    exports: { cn: { kind: 'cn' } },
  },
  '@/registry/ndeko/lib/icons': {
    item: 'icons',
    crate: true,
    exports: 'icons',
  },
  // motion's elements and `AnimatePresence` become the flavour crate's
  // motion module: `use_presence` for one element shown under a condition,
  // `use_swap` for one keyed child of `mode='popLayout'`. `Transition` and
  // `Variants` constants become `Transition` and `PresenceMotion` constants.
  'motion/react': {
    item: 'motion',
    crate: true,
    exports: {
      AnimatePresence: { kind: 'animate-presence' },
      motion: { kind: 'motion' },
      Transition: { kind: 'motion-type', name: 'Transition' },
      Variants: { kind: 'motion-type', name: 'Variants' },
    },
  },
  // A hook that returns an object: `const { sliderValue, … } = useSliderWithInput({…})`
  // becomes `let slider = use_slider_with_input(SliderWithInputOptions {…})`.
  // Each `signal` field becomes a local copy of the hook's signal, read as
  // a state; each `method` a call on the hook's value. A method's `params`
  // are the Rust types it takes: `&str`, `usize`, `vec:f64`, or
  // `input-event` for the field's own input event.
  '@/registry/ndeko/hooks/use-slider-with-input': {
    item: 'use-slider-with-input',
    path: 'hooks::use_slider_with_input',
    exports: {
      useSliderWithInput: {
        kind: 'struct-hook',
        rust: 'use_slider_with_input',
        local: 'slider',
        options: {
          struct: 'SliderWithInputOptions',
          fields: {
            minValue: { rust: 'min_value', type: 'f64', default: '0.0' },
            maxValue: { rust: 'max_value', type: 'f64', default: '100.0' },
            initialValue: { rust: 'initial_value', type: 'option:vec:f64' },
            defaultValue: { rust: 'default_value', type: 'option:vec:f64' },
          },
        },
        returns: {
          sliderValue: { kind: 'signal', rust: 'slider_value', type: 'vec:f64' },
          inputValues: { kind: 'signal', rust: 'input_values', type: 'vec:String' },
          showReset: { kind: 'signal', rust: 'show_reset', type: 'bool' },
          validateAndUpdateValue: { kind: 'method', rust: 'validate_and_update_value', params: ['&str', 'usize'] },
          handleInputChange: { kind: 'method', rust: 'handle_input_change', params: ['input-event', 'usize'] },
          handleSliderChange: { kind: 'method', rust: 'handle_slider_change', params: ['vec:f64'] },
          resetToDefault: { kind: 'method', rust: 'reset_to_default', params: [] },
        },
      },
    },
  },
  // A piece's own demonstration: its steps play while it is on screen.
  // Plays a scripted session into a reducer while the block is on screen.
  '@/registry/ndeko/hooks/use-session': {
    item: 'use-session',
    path: 'hooks::use_session',
    exports: { useSession: { kind: 'session-hook' } },
  },
  '@/registry/ndeko/hooks/use-autoplay': {
    item: 'use-autoplay',
    path: 'hooks::use_autoplay',
    exports: { useAutoplay: { kind: 'autoplay-hook' } },
  },
  // Timers that belong to the component: `schedule(task, delay)` runs a
  // task once later, `clearAll()` drops the ones still waiting.
  '@/registry/ndeko/hooks/use-timeouts': {
    item: 'use-timeouts',
    path: 'hooks::use_timeouts',
    exports: { useTimeouts: { kind: 'timeouts-hook' } },
  },
  // The tallest height a looping piece reached, kept as its minimum.
  '@/registry/ndeko/hooks/use-kept-height': {
    item: 'use-kept-height',
    path: 'hooks::use_kept_height',
    exports: { useKeptHeight: { kind: 'kept-height-hook' } },
  },
  '@/registry/ndeko/hooks/use-prefers-reduced-motion': {
    item: 'use-prefers-reduced-motion',
    crate: true,
    exports: { usePrefersReducedMotion: { kind: 'hook', name: 'usePrefersReducedMotion' } },
  },
};

/** React's own exports the translator reads. */
export const REACT_EXPORTS = new Set(['useState', 'useId', 'useEffect', 'useRef']);

/** The parts a file may need that the table does not hold yet, by module,
 * for the report: the lane that owns each one. */
export function ownerOf(module) {
  const match = /\/ui\/([^/]+)$/.exec(module);
  if (match === null) {
    return null;
  }
  return match[1];
}
