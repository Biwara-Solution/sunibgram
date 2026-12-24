import Link from 'next/link';
import { Empty } from '@/components/ui/Empty';

export default function NotFound() {
  return (
    <Empty title="This page does not exist">
      <Link href="/" className="button is-solid">
        Go to Home
      </Link>
    </Empty>
  );
}
