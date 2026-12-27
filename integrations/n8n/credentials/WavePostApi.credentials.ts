import type { IAuthenticateGeneric, ICredentialTestRequest, ICredentialType, INodeProperties } from 'n8n-workflow';

export class WavePostApi implements ICredentialType {
  name = 'wavepostApi';
  displayName = 'WavePost API';
  documentationUrl = 'https://github.com/blackshrub/wavepost#connect-your-programs';
  icon = 'file:../nodes/WavePost/wavepost.svg' as const;
  properties: INodeProperties[] = [
    {
      displayName: 'Address',
      name: 'url',
      type: 'string',
      default: 'http://localhost:3000',
      required: true,
      description: 'Where WavePost answers, as n8n reaches it. Add the path if it has one, such as https://example.com/whatsapp.',
    },
    {
      displayName: 'API Key',
      name: 'key',
      type: 'string',
      typeOptions: { password: true },
      default: '',
      required: true,
      description: 'Make a key for n8n in the dashboard under Keys. The trigger needs one that may manage webhooks.',
    },
  ];
  authenticate: IAuthenticateGeneric = {
    type: 'generic',
    properties: { headers: { Authorization: '=Bearer {{$credentials.key}}' } },
  };
  test: ICredentialTestRequest = {
    request: { baseURL: '={{$credentials.url.replace(/\\/+$/, "")}}', url: '/v1/devices' },
  };
}
