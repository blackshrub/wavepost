import { gateways } from '../scripts/gateways';
export const GET = () => new Response(JSON.stringify(gateways()));
