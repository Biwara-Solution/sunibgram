import type { NextConfig } from 'next';

const nextConfig: NextConfig = {
  output: 'standalone',
  // These pages became parts of /about, or went away. Old links keep working.
  async redirects() {
    return [
      {
        source: '/about/:page(mission|company|use-cases|threads|communities|messages|events|leaderboard|fox|hermes)',
        destination: '/about',
        permanent: false,
      },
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
