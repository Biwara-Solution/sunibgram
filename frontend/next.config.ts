import type { NextConfig } from 'next';

// Sent with every answer. No other site may frame a page, and only voice notes may use the microphone.
const securityHeaders = [
  { key: 'Content-Security-Policy', value: "frame-ancestors 'none'" },
  { key: 'X-Frame-Options', value: 'DENY' },
  { key: 'X-Content-Type-Options', value: 'nosniff' },
  { key: 'Referrer-Policy', value: 'strict-origin-when-cross-origin' },
  { key: 'Permissions-Policy', value: 'camera=(), geolocation=(), microphone=(self)' },
  // Browsers ignore it over plain http.
  ...(process.env.NODE_ENV === 'production' ? [{ key: 'Strict-Transport-Security', value: 'max-age=31536000' }] : []),
];

const nextConfig: NextConfig = {
  output: 'standalone',
  async headers() {
    return [{ source: '/:path*', headers: securityHeaders }];
  },
  // These pages became parts of /about, or went away. Old links keep working.
  async redirects() {
    return [
      {
        source: '/about/:page(mission|company|use-cases|threads|communities|messages|events|leaderboard|fox|hermes)',
        destination: '/about',
        permanent: false,
      },
      // Hidden for now. Remove a line here to show the page again.
      { source: '/leaderboard', destination: '/', permanent: false },
      { source: '/connect', destination: '/explore', permanent: false },
      { source: '/admin/trending-reports', destination: '/admin/reports', permanent: false },
    ];
  },
  async rewrites() {
    return [
      {
        source: '/api/:path*',
        destination: `${process.env.API_URL || 'http://localhost:8080'}/api/:path*`,
      },
    ];
  },
};

export default nextConfig;
