import type { HelpText } from '#lib/features/about/texts/page.ts';

export const help: HelpText = {
  title: 'Bantuan Sunibgram: bergabung, akun, postingan, dan acara',
  description:
    'Kode tidak masuk, lupa kata sandi, akun privat, polling, kolom, komunitas, laporan, dan menghapus akun. Jawabannya singkat.',
  heading: 'Butuh bantuan apa?',
  lead: 'Pertanyaanmu tidak ada di sini? Tulis ke [sunibgram@gmail.com](mailto:sunibgram@gmail.com).',
  onPage: 'Topik',
  search: 'Cari di jawaban',
  found: {
    one: '1 jawaban untuk “{words}”',
    many: '{count} jawaban untuk “{words}”',
    none: 'Tidak ada jawaban untuk “{words}”. Coba satu kata, atau tulis ke kami.',
  },
  parts: [
    {
      id: 'joining',
      name: 'Bergabung',
      questions: [
        {
          name: 'Siapa yang bisa bergabung?',
          text: 'Untuk sekarang, semua yang punya email @binus.ac.id. Kami kirim kode ke email itu untuk memastikan alamatnya milikmu.',
        },
        {
          name: 'Kodenya tidak masuk',
          text: 'Cek folder Junk dulu. Kode berlaku 10 menit, dan kamu bisa minta yang baru di layar yang sama. Setelah tiga kode, tunggu 10 menit.',
        },
        {
          name: 'Aku lupa kata sandi',
          text: '[Atur ulang](/forgot-password) dengan kode yang kami kirim ke email BINUS-mu.',
        },
        {
          name: 'Apa harus memasang sesuatu?',
          text: 'Tidak. Sunibgram jalan di browser HP atau komputermu.',
        },
        {
          name: 'Apa orang di demonya nyata?',
          text: 'Tidak. Demo di halaman ini memang aplikasinya langsung, tetapi orang, UKM, dan angkanya hanya contoh.',
        },
      ],
    },
    {
      id: 'account',
      name: 'Akunmu',
      questions: [
        {
          name: 'Apa nama, username, atau fakultas bisa diganti?',
          text: 'Nama dan username bisa. Buka Edit profile. Di sana juga tertulis kapan kamu bisa menggantinya lagi. Fakultas tetap seperti yang kamu pilih saat bergabung. Tulis ke kami kalau salah.',
        },
        {
          name: 'Bagaimana membuat akunku privat?',
          text: 'Di Settings, bagian Privacy. Setelah itu hanya pengikut yang kamu terima yang melihat postinganmu. Pengikut yang sudah ada tetap ada.',
        },
        {
          name: 'Bisa hapus akun?',
          text: 'Bisa, di Settings, bagian Account. Sejak saat itu tidak ada yang bisa melihat akunmu, dan setelah 30 hari akunnya dihapus selamanya. Masuk sebelum itu kalau mau tetap menyimpannya.',
        },
      ],
    },
    {
      id: 'posts',
      name: 'Postingan dan feed',
      questions: [
        {
          name: 'Apa itu postingan 24 jam?',
          text: 'Postingan yang hilang sehari kemudian. Tekan ikon jam di jendela postingan baru. Balasannya masuk ke pesanmu, dan hanya kamu yang melihat siapa yang menyukainya. Setelah itu postingannya ada di arsipmu.',
        },
        {
          name: 'Bagaimana cara kerja polling?',
          text: 'Kamu memberi dua sampai empat pilihan dan menentukan lamanya, dari satu jam sampai tujuh hari. Hasilnya terlihat setelah memilih, atau saat polling tutup. Postingan di komunitas tidak bisa berisi polling.',
        },
        {
          name: 'Bisa buat feed sendiri?',
          text: 'Bisa. Tekan tombol plus di samping daftar feed-mu, lalu pilih sampai lima topik dan 50 orang. Feed publik bisa ditambahkan orang lain.',
        },
        {
          name: 'Apa itu kolom?',
          text: 'Sampai lima feed berdampingan, misalnya For you, Following, dan Activity. Di layar lebar, tekan Feed options di atas Home dan pilih Open columns.',
        },
        {
          name: 'Di mana postingan yang aku simpan?',
          text: 'Di Saved pada menu. Tahan ikon bookmark sebuah postingan untuk memasukkannya ke koleksi. Kamu bisa membuat sampai 50 koleksi, dan orang lain tidak melihatnya.',
        },
        {
          name: 'Siapa yang melihat postinganku?',
          text: 'Insights di profilmu menunjukkan seberapa sering postinganmu dilihat dan di mana, untuk 7, 30, atau 90 hari terakhir. Yang terlihat angka, bukan nama, dan hanya kamu yang bisa membukanya.',
        },
        {
          name: 'Kenapa aku melihat postingan ini?',
          text: 'Buka menu postingannya dan pilih Why you see this. Selebihnya dijelaskan di [Cara kerja feed](/about/algorithm).',
        },
      ],
    },
    {
      id: 'communities',
      name: 'Komunitas dan acara',
      questions: [
        {
          name: 'Apa beda komunitas publik dan privat?',
          text: 'Komunitas publik bisa dibaca dan diikuti semua orang. Komunitas privat minta izin adminnya dulu, dan hanya anggota yang membaca postingannya.',
        },
        {
          name: 'Kenapa sebuah acara disebut resmi?',
          text: 'Penyelenggaranya mengirim dokumen, dan admin sudah memeriksanya. Semua mahasiswa juga bisa menambah acara tidak resmi ke kalender. Yang itu tidak diperiksa dulu.',
        },
      ],
    },
    {
      id: 'safety',
      name: 'Keamanan',
      questions: [
        {
          name: 'Bagaimana cara melapor?',
          text: 'Buka menu postingan atau profilnya dan pilih Report. Admin membacanya. Orangnya tidak diberi tahu siapa pelapornya.',
        },
        {
          name: 'Siapa yang bisa membaca pesanku?',
          text: 'Orang di percakapan itu. Teksnya dienkripsi di database kami, tetapi kuncinya kami pegang, jadi ini bukan enkripsi end-to-end. Admin tidak punya halaman untuk membaca pesan.',
        },
      ],
    },
  ],
};
