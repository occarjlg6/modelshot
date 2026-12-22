import { defineMiddleware } from 'astro:middleware';

/** The headers of public/_headers for pages that are made on demand. */
export const onRequest = defineMiddleware(async (_, next) => {
  const response = await next();
  response.headers.set('X-Content-Type-Options', 'nosniff');
  response.headers.set('Referrer-Policy', 'strict-origin-when-cross-origin');
  response.headers.set('Permissions-Policy', 'camera=(), microphone=(), geolocation=()');
  response.headers.set('Strict-Transport-Security', 'max-age=31536000');
  // Added to the policy that Astro writes for the scripts of the page.
  response.headers.append('Content-Security-Policy', "frame-ancestors 'none'");
  return response;
});
