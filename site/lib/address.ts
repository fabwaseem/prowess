/** Vercel tells the build which domain the site has. */
const domain = process.env.VERCEL_PROJECT_PRODUCTION_URL;
export const ADDRESS = domain ? `https://${domain}` : "http://localhost:3000";
