import { notFound } from 'next/navigation';

/** Every address that has no page. Without it Next sends one ready page for all of them, drawn without knowing the address, and MainWrapper needs the address. */
export default function UnknownPage() {
  notFound();
}
