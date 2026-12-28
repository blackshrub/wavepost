// "Send and Wait for the Answer": sends a message and holds the workflow until the person writes back.
import { createHmac, timingSafeEqual } from 'node:crypto';
import type { IDataObject, IExecuteFunctions, IHttpRequestMethods, INodeExecutionData, INodeProperties, IWebhookFunctions, IWebhookResponseData } from 'n8n-workflow';
import { NodeApiError, NodeOperationError } from 'n8n-workflow';

export const ASK = 'messages_ask';

/** The same for every try of one step, and for nothing else. Two n8n servers, or one that was set up again, count their runs from 1. */
export const once = (step: IExecuteFunctions) =>
  `n8n-${step.getInstanceId().slice(0, 12)}-${step.getWorkflow().id}-${step.getExecutionId()}-${step.getNode().id}`;

export const ASK_FIELDS: INodeProperties[] = [
  { displayName: 'To', name: 'to', type: 'string', default: '', required: true, description: 'Phone number with country code' },
  { displayName: 'Text', name: 'text', type: 'string', default: '', required: true, typeOptions: { rows: 4 }, description: 'What to ask' },
  {
    displayName: 'Choices',
    name: 'choices',
    type: 'string',
    typeOptions: { multipleValues: true, multipleValueButtonText: 'Add Choice' },
    default: [],
    description: 'Shown as a poll with 2 to 12 answers. The person can also write something else.',
  },
  {
    displayName: 'Wait at Most (Minutes)',
    name: 'wait_minutes',
    type: 'number',
    typeOptions: { minValue: 1 },
    default: 1440,
    description: 'After this time the workflow goes on with the item it had. An answer brings the field "answered", so check that one next.',
  },
];

type Hook = { id: string };

/** The same on both sides of the wait, and nobody without the key can make it. */
const secretOf = (key: unknown, node: string) => createHmac('sha256', String(key)).update(`answer for ${node}`).digest('hex');

export async function askAndWait(this: IExecuteFunctions, base: string): Promise<INodeExecutionData[][]> {
  const items = this.getInputData();
  const stop = (message: string, description: string) => new NodeOperationError(this.getNode(), message, { description });
  if (items.length !== 1) throw stop('This step asks one person at a time', `It got ${items.length} items. Put a "Loop Over Items" node with a batch size of 1 before it.`);
  const device = this.getNodeParameter('device', 0, '', { extractValue: true }) as string;
  if (!device) throw stop('No device is chosen', 'Choose the number that sends the message.');
  const to = String(this.getNodeParameter('to', 0));
  const text = this.getNodeParameter('text', 0) as string;
  const choices = (this.getNodeParameter('choices', 0, []) as string[]).filter((c) => c !== '');
  const until = Math.floor(Date.now() / 1000) + Math.round(Math.max(1, Number(this.getNodeParameter('wait_minutes', 0, 1440))) * 60);
  const { key } = await this.getCredentials<{ key: string }>('wavepostApi');

  const ask = async (method: IHttpRequestMethods, path: string, body?: IDataObject, headers: IDataObject = {}) => {
    const options = { method, url: `${base}/v1${path}`, body, headers, json: true, returnFullResponse: true, ignoreHttpStatusErrors: true };
    const answer = (await this.helpers.httpRequestWithAuthentication.call(this, 'wavepostApi', options)) as { statusCode: number; body: IDataObject };
    if (answer.statusCode < 400) return answer.body;
    const why = (answer.body as { error?: { code?: string; message?: string } } | undefined)?.error;
    const manage = answer.statusCode === 403 && path.startsWith('/webhooks');
    throw new NodeApiError(this.getNode(), (answer.body ?? {}) as never, {
      httpCode: String(answer.statusCode),
      message: manage ? 'The key may not wait for an answer' : why?.message,
      description: manage ? 'Give the key of n8n the right "manage" in the dashboard of WavePost under Keys.' : why?.code,
    });
  };

  // The ear comes before the question, so that the fastest answer is heard too.
  const hook = (await ask('POST', '/webhooks', {
    device,
    url: String(this.getWorkflowDataProxy(0).$execution.resumeUrl),
    secret: secretOf(key, this.getNode().id),
    events: choices.length ? ['message', 'message.poll_vote'] : ['message'],
    chats: [to],
    skip_own: true,
    once: true,
    until,
  })) as Hook;
  try {
    const [kind, content] = choices.length ? ['poll', { question: text, options: choices }] : ['text', { text }];
    const again = { 'Idempotency-Key': `${once(this)}-${this.getWorkflowDataProxy(0).$runIndex}-ask` };
    const sent = await ask('POST', `/devices/${encodeURIComponent(device)}/messages/${kind}`, { to, ...content }, again);
    // A username, a hidden number or an old form of a number: the answer comes from the chat WhatsApp knows.
    const chat = String(sent.chat ?? '');
    if (chat && chat.split('@')[0] !== to.replace(/\D/g, '')) await ask('PATCH', `/webhooks/${encodeURIComponent(hook.id)}`, { chats: [chat] });
  } catch (error) {
    await ask('DELETE', `/webhooks/${encodeURIComponent(hook.id)}`).catch(() => {});
    throw error;
  }
  await this.putExecutionToWait(new Date(until * 1000));
  return [items];
}

export async function answered(this: IWebhookFunctions): Promise<IWebhookResponseData> {
  const request = this.getRequestObject();
  if (!request.rawBody) await request.readRawBody();
  const { key } = await this.getCredentials<{ key: string }>('wavepostApi');
  const sent = Buffer.from(String(this.getHeaderData()['x-hub-signature-256'] ?? ''));
  const ours = Buffer.from(`sha256=${createHmac('sha256', secretOf(key, this.getNode().id)).update(request.rawBody).digest('hex')}`);
  if (sent.length !== ours.length || !timingSafeEqual(sent, ours)) {
    this.getResponseObject().status(401).json({ message: 'The signature does not fit' });
    return { noWebhookResponse: true };
  }
  const { event, payload } = this.getBodyData() as { event: string; payload: IDataObject };
  const picked = event === 'message.poll_vote' ? (payload.options as string[]) : [];
  const text = picked.length ? picked.join(', ') : ((payload.body ?? payload.text ?? payload.caption ?? '') as string);
  return { workflowData: [[{ json: { answered: true, text, picked, from: payload.from, name: payload.from_name, message: payload } }]] };
}
