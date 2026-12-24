import type { Metadata } from 'next';

export const metadata: Metadata = {
  title: 'Our story',
  description: 'Why a few BINUS students built their own social app.',
};

export default function StoryPage() {
  return (
    <>
      <h1>Our story</h1>
      <p>
        Most social apps treat everyone the same, whether you share a lecture hall or live on the other side of the planet. That
        works for the open internet. It does not work for a campus.
      </p>
      <p>
        So we built a smaller one. The people you see on Sunibgram are people you can meet, because everyone signs in with a
        @binus.ac.id email.
      </p>

      <h2>Who we are</h2>
      <p>A team of BINUS students in Jakarta, building the app we wished we had on our first day.</p>

      <h2>Who it is for</h2>
      <p>Anyone with a BINUS email, in every faculty, on every campus and in every year.</p>

      <h2>What we believe</h2>
      <p>
        <b>Email first.</b> We would rather grow slower than open the door to accounts that nobody can place.
      </p>
      <p>
        <b>Small is fine.</b> A feed the size of a campus shows you fewer posts, and more of them are about your week.
      </p>
      <p>
        <b>Independent on purpose.</b> We are not an official BINUS product. That keeps decisions close to the students who use
        the app.
      </p>
    </>
  );
}
