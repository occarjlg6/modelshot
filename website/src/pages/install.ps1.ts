import type { APIRoute } from 'astro';
import icon from '../../../crates/modelshot-desktop/assets/modelshot.svg?raw';
import script from '../../installers/install.ps1?raw';
import { render } from '../../installers/render.mjs';

export const GET: APIRoute = () => new Response(render(script, icon));
