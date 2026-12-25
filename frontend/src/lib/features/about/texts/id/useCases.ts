import type { UseCasesText } from '#lib/features/about/texts/page.ts';

export const useCases: UseCasesText = {
  title: 'Cara mahasiswa memakai Sunibgram: minggu pertama, kelas, UKM, dan acara',
  description:
    'Minggu pertama di kampus, tugas kelompok, UKM, acara, atau minggu ujian. Apa yang bisa kamu lakukan di Sunibgram, dan di mana letaknya.',
  heading: 'Lima minggu di kampus.',
  lead: 'Gunanya aplikasi yang sama di minggu pertama, saat tugas kelompok, dan saat kuisnya besok.',
  choose: 'Minggumu yang mana?',
  weeks: [
    { name: 'Minggu pertama', text: 'Kamu belum kenal siapa-siapa. Buka My faculty, baca yang ditanyakan orang, dan jawab satu hal yang kamu tahu.', to: '/about/feeds#faculty', link: 'Fakultasku', scene: 'faculty', demo: 'Feed satu fakultas dibuka, dan satu postingannya disukai' },
    { name: 'Tugas kelompok', text: 'Buat grup untuk kalian berempat. Kirim foto papan tulis sebelum dihapus.', to: '/about/messages#groups', link: 'Chat grup', scene: 'groups', demo: 'Sebuah grup dibuat dengan dua orang, dan keduanya menjawab' },
    { name: 'UKM', text: 'Buatkan komunitas dengan aturannya sendiri. Anggota baru minta izin, dan kamu sematkan yang perlu mereka baca.', to: '/about/communities#admins', link: 'Alat admin', scene: 'admins', demo: 'Seorang admin menerima dua permintaan dan menyematkan satu postingan' },
    { name: 'Acara', text: 'Masukkan ke kalender, undang orang, dan jawab pertanyaannya di satu tempat.', to: '/about/events#your-own', link: 'Acaramu sendiri', scene: 'ownEvent', demo: 'Acara main board game dibuat, dan dua orang diundang' },
    { name: 'Ujian', text: 'Buat feed untuk mata kuliahnya, dan simpan jawaban yang bagus ke dalam koleksi.', to: '/about/feeds#own', link: 'Feed buatanmu', scene: 'ownFeed', demo: 'Feed untuk minggu kuis dibuat dari satu topik dan satu orang, lalu dijadikan publik' },
  ],
};
