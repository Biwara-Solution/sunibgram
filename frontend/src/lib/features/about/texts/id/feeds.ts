import type { FeatureText } from '#lib/features/about/texts/page.ts';

export const feeds: FeatureText = {
  title: 'Feed di Sunibgram: fakultasmu, feed buatanmu, kolom, dan postingan tersimpan',
  description:
    'Baca khusus fakultasmu, buat feed dari topik dan orang, jajarkan sampai lima feed, dan rapikan postingan tersimpan ke dalam koleksi.',
  heading: 'Baca kampus dengan caramu.',
  lead: 'For you menyusun postingan untukmu. Di sebelahnya ada feed yang kamu atur sendiri, dan itu selalu dari yang terbaru.',
  onPage: 'Di halaman ini',
  sections: [
    {
      id: 'faculty',
      tab: 'Fakultasku',
      scene: 'faculty',
      name: 'Fakultasku',
      text: 'Hanya postingan dari orang di fakultasmu. Pas untuk pertanyaan yang cuma mereka yang tahu jawabannya.',
      points: [
        'Sudah ada sejak hari pertama, tanpa diatur',
        'Dari yang terbaru',
        'Singkatan di samping username adalah fakultasnya',
      ],
      demo: 'Feed satu fakultas dibuka, dan satu postingannya disukai',
    },
    {
      id: 'own',
      tab: 'Buatanmu',
      scene: 'ownFeed',
      name: 'Buat sendiri',
      text: 'Beri nama, tambahkan kata dan orang, lalu feed-nya terisi dengan postingan yang cocok.',
      points: [
        'Sampai lima topik dan 50 orang dalam satu feed',
        'Sampai 20 feed',
        'Jadikan publik, dan orang lain bisa menambahkannya',
      ],
      demo: 'Feed untuk minggu kuis dibuat dari satu topik dan satu orang, lalu dijadikan publik',
    },
    {
      id: 'columns',
      tab: 'Kolom',
      scene: 'columns',
      name: 'Kolom berdampingan',
      text: 'Di layar lebar kamu bisa membuka sampai lima sekaligus, misalnya For you, Following, dan Activity.',
      points: ['Setiap kolom digulir sendiri', 'Geser ke kiri atau ke kanan', 'Komputermu mengingat susunannya'],
      demo: 'Fakultasku ditambahkan sebagai kolom dan digeser ke kiri',
    },
    {
      id: 'saved',
      tab: 'Tersimpan',
      scene: 'saved',
      name: 'Simpan untuk nanti',
      text: 'Tekan ikon bookmark, dan postingannya ada di Saved. Masukkan ke koleksi kalau simpananmu banyak.',
      points: [
        'Sampai 50 koleksi',
        'Orang lain tidak melihat yang kamu simpan',
        'Satu postingan bisa masuk ke beberapa koleksi',
      ],
      demo: 'Satu postingan disimpan, dimasukkan ke koleksi baru, lalu dibuka lagi di sana',
    },
  ],
  limits: {
    title: 'Isi tiap feed.',
    rows: [
      { name: 'For you', text: 'Yang mungkin kamu balas, bagikan, atau simpan tampil duluan.' },
      { name: 'Following', text: 'Orang yang kamu ikuti, dari yang terbaru.' },
      { name: 'My faculty', text: 'Fakultasmu, dari yang terbaru.' },
      { name: 'Feed buatanmu', text: 'Topik dan orang pilihanmu, dari yang terbaru.' },
    ],
  },
};
