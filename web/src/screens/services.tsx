// The programs a bot can live in, and what each of them needs.
import { type JSX, Show } from 'solid-js';
import type { Service } from '../types';
import { Icon } from '../ui/icons';

export type Kind = Service['type'];
export type Asks = {
  name: string;
  label: string;
  hint?: JSX.Element;
  place?: string;
  /** Said when it is empty. Without it the field may stay empty. */
  needed?: string;
  as?: 'secret' | 'area' | 'secret-area' | 'tick' | 'select' | 'model';
  options?: [string, string][];
  /** Behind a door, which says when it is needed. */
  rare?: boolean;
  /** Not asked while somebody connects it. It stands on the page of the bot. */
  later?: boolean;
  /** Stands there in a group of its own, "What it knows". */
  knows?: boolean;
};
export type About = {
  kind: Kind;
  /** The end of its address, for the second one of a kind. */
  route?: string;
  name: string;
  /** What to have at hand, for the page where somebody picks one. */
  need: string;
  fields: Asks[];
  /** Filled in already. */
  start?: Record<string, unknown>;
  /** What the door over the rare fields says. */
  door?: string;
  /** Drawn on a 24 px grid. From Simple Icons, which gives them away freely (CC0). */
  mark?: string;
};
const SIGN_IN = 'It asks for a key';
const API: Asks = {
  name: 'api',
  label: 'Way of asking',
  as: 'select',
  options: [
    ['chat', 'Chat completions, which every server has'],
    ['responses', 'Responses, for the tools of OpenAI'],
  ],
  rare: true,
  later: true,
};
/** What a model is told before it answers. */
const KNOWS: Asks[] = [
  {
    name: 'instructions',
    label: 'What the bot has to know',
    as: 'area',
    place: 'You answer for a bakery in Bandung. We are open from 7 to 5. A birthday cake is ordered two days ahead.',
    hint: 'Who it speaks for, what it may promise, and when it calls a person.',
    later: true,
    knows: true,
  },
  { name: 'may_call_person', label: 'It may hand the chat to a person by itself', as: 'tick', later: true, knows: true },
];

/** Lives in the gateway itself and asks for nothing. */
export const PRACTICE: About = { kind: 'practice', name: 'Practice bot', need: 'Nothing to fill in', fields: [] };

/** The first six are the ones people ask for most. The others stand behind a door. */
export const OFTEN = 6;
export const SERVICES: About[] = [
  {
    kind: 'n8n',
    name: 'n8n',
    door: 'The node asks for a sign-in',
    need: 'The address of a Chat Trigger or Webhook node',
    mark: 'M4.8 16.8c.45 0 .6-.15.6-.6V15c0-1.8.6-2.4 2.4-2.4H9c1.8 0 2.4.6 2.4 2.4v1.2c0 .45.15.6.6.6s.6-.15.6-.6V15c0-1.8.6-2.4 2.4-2.4h1.2c1.8 0 2.4.6 2.4 2.4v1.2c0 .45.15.6.6.6s.6-.15.6-.6V15c0-1.8.6-2.4 2.4-2.4h1.2c.45 0 .6-.15.6-.6s-.15-.6-.6-.6h-1.2c-1.8 0-2.4-.6-2.4-2.4V7.8c0-.45-.15-.6-.6-.6s-.6.15-.6.6V9c0 1.8-.6 2.4-2.4 2.4H15c-1.8 0-2.4-.6-2.4-2.4V7.8c0-.45-.15-.6-.6-.6s-.6.15-.6.6V9c0 1.8-.6 2.4-2.4 2.4H7.8c-1.8 0-2.4-.6-2.4-2.4V7.8c0-.45-.15-.6-.6-.6s-.6.15-.6.6V9c0 1.8-.6 2.4-2.4 2.4H.6c-.45 0-.6.15-.6.6s.15.6.6.6h1.2c1.8 0 2.4.6 2.4 2.4v1.2c0 .45.15.6.6.6',
    fields: [
      {
        name: 'url',
        label: 'Address',
        place: 'https://n8n.example.com/webhook/…/chat',
        needed: 'Paste the address of the Chat Trigger or the Webhook node.',
        hint: 'In n8n, make the Chat Trigger public and copy its Chat URL. The workflow has to be active.',
      },
      { name: 'user', label: 'User name', hint: 'Leave it empty when the node wants a token.', rare: true },
      { name: 'key', label: 'Password or token', as: 'secret', rare: true },
    ],
  },
  {
    kind: 'openai',
    name: 'OpenAI',
    need: 'A key',
    fields: [
      {
        name: 'key',
        label: 'Key',
        as: 'secret',
        needed: 'Paste the key.',
        hint: 'On platform.openai.com, under API keys. It begins with sk-.',
      },
      { name: 'model', label: 'Model', as: 'model', needed: 'Choose which model answers.' },
      ...KNOWS,
      { name: 'url', label: 'Server', place: 'https://api.openai.com/v1', hint: 'Empty for OpenAI itself.', rare: true, later: true },
      API,
    ],
  },
  {
    kind: 'openai',
    route: 'models',
    name: 'Another model service',
    need: 'The address of OpenRouter, Groq, Ollama or another',
    door: SIGN_IN,
    fields: [
      {
        name: 'url',
        label: 'Address',
        place: 'https://openrouter.ai/api/v1',
        needed: 'Write the address of the service.',
        hint: 'Look for “OpenAI compatible” in its help. The address often ends with /v1.',
      },
      { name: 'model', label: 'Model', as: 'model', needed: 'Choose which model answers.' },
      ...KNOWS,
      { name: 'key', label: 'Key', as: 'secret', rare: true },
      API,
    ],
  },
  {
    kind: 'typebot',
    name: 'Typebot',
    need: 'The address of a published flow',
    fields: [
      {
        name: 'url',
        label: 'Address of the flow',
        place: 'https://typebot.co/my-flow',
        needed: 'Paste the address of the published flow.',
        hint: 'In Typebot, open Share and copy the address people would open.',
      },
    ],
  },
  {
    kind: 'dify',
    name: 'Dify',
    need: 'The API key of an app',
    mark: 'm22.417 9.334-1.333 4.333-1.334-4.333h-1.583L20.1 14.94c.2.583-.14 1.06-.756 1.06h-.678v1.334h.996c.869 0 1.65-.55 1.945-1.367L24 9.334ZM2.833 6.667H0v8.666h2.833c3.5 0 4.5-2 4.5-4.333s-1-4.334-4.5-4.334zM2.866 14H1.6V8h1.266c2.013 0 2.867.988 2.867 3s-.854 3-2.867 3m11-5.267v.6h-1.532v1.334h1.533V14h-2.534V9.334H8v1.334h1.867V14h-2.2v1.334h10V14h-2.332v-3.333h2.333V9.334h-2.333V8h2.333V6.667h-1.733a2.07 2.07 0 0 0-2.067 2.067Zm-3.266-.2c.681 0 .933-.417.933-.933 0-.515-.252-.933-.933-.933-.68 0-.934.418-.934.933s.253.934.934.934',
    start: { url: 'https://api.dify.ai/v1' },
    door: 'You run Dify yourself, or it is a workflow',
    fields: [
      {
        name: 'key',
        label: 'API key of the app',
        as: 'secret',
        needed: 'Paste the API key of the app.',
        hint: 'In Dify, under API Access.',
      },
      {
        name: 'app',
        label: 'Kind of app',
        as: 'select',
        options: [
          ['chat', 'Chatbot, agent or chatflow'],
          ['workflow', 'Workflow'],
          ['completion', 'Text generator'],
        ],
      },
      { name: 'url', label: 'Server', needed: 'Write the address of the API.', hint: 'Change it when you run Dify yourself.', rare: true },
      { name: 'input', label: 'Input that takes the message', place: 'query', hint: 'For a workflow or a text generator.', rare: true },
      { name: 'output', label: 'Output that holds the answer', hint: 'For a workflow. Empty means its first text.', rare: true },
    ],
  },
  {
    kind: 'http',
    name: 'Your own program',
    door: SIGN_IN,
    need: 'An address that answers with a text',
    fields: [
      {
        name: 'url',
        label: 'Address',
        place: 'https://example.com/whatsapp-bot',
        needed: 'Write the address of your program.',
        hint: 'It gets a POST with the message as JSON. A plain text is enough as an answer.',
      },
      { name: 'key', label: 'Key', as: 'secret', hint: 'Sent along as a bearer token, so that your program knows who asks.', rare: true },
    ],
  },
  {
    kind: 'flowise',
    name: 'Flowise',
    door: SIGN_IN,
    need: 'The prediction address of a chatflow or agentflow',
    fields: [
      {
        name: 'url',
        label: 'Prediction address',
        place: 'https://flowise.example.com/api/v1/prediction/…',
        needed: 'Paste the prediction address of the flow.',
        hint: 'In Flowise, press the code button of the flow and copy the address.',
      },
      { name: 'key', label: 'Key', as: 'secret', rare: true },
    ],
  },
  {
    kind: 'langflow',
    name: 'Langflow',
    door: SIGN_IN,
    need: 'The run address of a flow',
    mark: 'M9.755 1.52h-.001c-.31 0-.608.124-.828.343L4.037 6.752a1.17 1.17 0 0 1-.827.343H1.17A1.17 1.17 0 0 0 0 8.295l.052 1.984a1.17 1.17 0 0 0 1.17 1.14h2.37c.31 0 .607-.124.827-.344l4.93-4.93c.22-.22.517-.343.827-.343h2.874a1.17 1.17 0 0 0 1.17-1.17V2.69a1.17 1.17 0 0 0-1.17-1.17zm9.78 2.503c-.31 0-.608.123-.828.343l-4.889 4.889a1.17 1.17 0 0 1-.827.342h-2.756c-.31 0-.608.124-.827.344L4.15 15.197a1.17 1.17 0 0 1-.827.343H1.32a1.17 1.17 0 0 0-1.17 1.17v1.996c0 .646.524 1.17 1.17 1.17h2.017c.302 0 .592-.116.81-.325l5.535-5.304a1.17 1.17 0 0 1 .81-.326h2.88c.31 0 .607-.123.827-.342l4.93-4.93c.22-.22.517-.344.827-.344h2.873A1.17 1.17 0 0 0 24 7.135V5.193a1.17 1.17 0 0 0-1.17-1.17h-3.294zm0 8.559c-.31 0-.608.123-.828.343l-4.889 4.889a1.17 1.17 0 0 1-.827.343h-2.04a1.17 1.17 0 0 0-1.17 1.2l.052 1.984a1.17 1.17 0 0 0 1.17 1.14h2.37c.31 0 .607-.124.827-.343l4.93-4.93c.22-.22.517-.343.827-.343h2.873a1.17 1.17 0 0 0 1.17-1.17v-1.943a1.17 1.17 0 0 0-1.17-1.17h-3.294Z',
    fields: [
      {
        name: 'url',
        label: 'Run address',
        place: 'https://langflow.example.com/api/v1/run/…',
        needed: 'Paste the run address of the flow.',
        hint: 'In Langflow, under Share and API access.',
      },
      { name: 'key', label: 'Key', as: 'secret', rare: true },
    ],
  },
  {
    kind: 'dialogflow',
    name: 'Dialogflow',
    need: 'The key file of a service account, for ES and CX',
    door: 'It is a CX agent, or speaks another language',
    mark: 'M11.996 0a1.639 1.639 0 0 0-.82.22L3.344 4.74a1.648 1.648 0 0 0-.535.498l9.136 5.28 9.213-5.32a1.652 1.652 0 0 0-.51-.458L12.818.22a1.639 1.639 0 0 0-.822-.22zm9.336 5.5l-9.387 5.422-9.3-5.373a1.648 1.648 0 0 0-.12.615v9.043a1.643 1.643 0 0 0 .819 1.42l3.918 2.266v4.617a.493.493 0 0 0 .74.424l12.654-7.303a1.639 1.639 0 0 0 .819-1.42V6.162a1.652 1.652 0 0 0-.143-.662z',
    fields: [
      {
        name: 'key',
        label: 'Key file',
        as: 'secret-area',
        place: '{ "type": "service_account", … }',
        needed: 'Paste everything that is in the key file.',
        hint: 'Google Cloud gives it for a service account that may use Dialogflow. Paste the whole file.',
      },
      {
        name: 'agent',
        label: 'Agent',
        place: 'projects/…/locations/…/agents/…',
        hint: 'Only for CX. For ES the key file is enough.',
        rare: true,
      },
      { name: 'language', label: 'Language', place: 'en', hint: 'The code of the language the agent speaks.', rare: true },
    ],
  },
  {
    kind: 'voiceflow',
    name: 'Voiceflow',
    door: 'It is not the production version',
    need: 'The Dialog Manager API key of an agent',
    fields: [
      { name: 'key', label: 'API key', as: 'secret', needed: 'Paste the API key of the agent.', hint: 'It begins with VF.DM.' },
      { name: 'version', label: 'Version', place: 'production', rare: true },
    ],
  },
  {
    kind: 'botpress',
    name: 'Botpress',
    need: 'The webhook address of the Chat integration',
    fields: [
      {
        name: 'url',
        label: 'Webhook address',
        place: 'https://chat.botpress.cloud/…',
        needed: 'Paste the webhook address of the Chat integration.',
        hint: 'In Botpress, install the Chat integration and copy its webhook URL.',
      },
    ],
  },
  {
    kind: 'direct_line',
    name: 'Copilot Studio',
    need: 'The Direct Line secret. Also for the Bot Framework',
    fields: [{ name: 'key', label: 'Direct Line secret', as: 'secret', needed: 'Paste the secret of the Direct Line channel.' }],
  },
  {
    kind: 'rasa',
    name: 'Rasa',
    door: 'It asks for a token',
    need: 'The address of a server with the REST channel',
    mark: 'm20.848 15.852-3.882-2.034H.97V7.515h22.06v6.303h-2.182v2.034ZM0 6.545v8.243h16.727l5.091 2.667v-2.667H24V6.545H0Zm1.94 1.94h4.12v2.18l-1.33.517 1.362 1.666H4.84l-1.06-1.296-.87.339v.957h-.97V8.485ZM8 12.848h-.97V8.485h4.364v4.363h-.97v-1.454H8v1.454Zm4.364-1.696V8.485h4.363v.97h-3.394v.727h3.394v2.666h-4.363v-.97h3.394v-.726h-3.394Zm5.333-.243V8.485h4.364v4.363h-.97v-1.454h-2.424v1.454h-.97V10.91Zm-14.788-.06 2.182-.848v-.546H2.909v1.395ZM8 9.456v.97h2.424v-.97H8Zm13.09.97v-.97h-2.423v.97h2.424Z',
    fields: [
      { name: 'url', label: 'Address of the server', place: 'https://rasa.example.com', needed: 'Write the address of the Rasa server.' },
      { name: 'key', label: 'Token', as: 'secret', rare: true },
    ],
  },
  {
    kind: 'a2a',
    name: 'Agent2Agent',
    door: SIGN_IN,
    need: 'The address of an agent that speaks A2A',
    fields: [
      { name: 'url', label: 'Address of the agent', needed: 'Write the address of the agent.' },
      { name: 'key', label: 'Key', as: 'secret', rare: true },
    ],
  },
];
/** The service at the end of an address of the page. */
export const service = (route: string) => SERVICES.find((s) => (s.route ?? s.kind) === route);
/** The service a saved bot lives in. What speaks like OpenAI at another address is its own one. */
export const serviceOf = (s: Record<string, unknown>) =>
  s.type === PRACTICE.kind
    ? PRACTICE
    : service(s.type === 'openai' && s.url && !String(s.url).includes('//api.openai.com') ? 'models' : String(s.type));

/** The mark of a service, or its first letter. Your own program gets the sign of code. */
export const Badge = (p: { kind: string }) => (
  <span class="logo" aria-hidden="true">
    <Show
      when={service(p.kind)?.mark}
      fallback={
        <Show when={['http', 'openai', PRACTICE.kind].includes(p.kind)} fallback={service(p.kind)?.name[0]}>
          <Icon name={p.kind === 'http' ? 'code' : 'bot'} />
        </Show>
      }
    >
      {(d) => (
        <svg viewBox="0 0 24 24" width="22" height="22" fill="currentColor" aria-hidden="true">
          <path d={d()} />
        </svg>
      )}
    </Show>
  </span>
);
