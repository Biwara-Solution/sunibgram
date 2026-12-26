import type { ReadingText } from '#lib/features/about/texts/page.ts';

// The same promises as in ../en/privacy.ts. Change both together.
export const privacy: ReadingText = {
  title: 'Apa yang disimpan Sunibgram tentangmu, dan siapa yang melihatnya',
  description:
    'Data apa yang disimpan Sunibgram, untuk apa, siapa yang melihatnya, di mana, dan berapa lama. Menurut UU Pelindungan Data Pribadi.',
  heading: 'Privasi',
  lead: 'Apa yang kami simpan tentangmu, kenapa, dan berapa lama.',
  onPage: 'Di halaman ini',
  changed: 'Terakhir diubah Desember 2026',
  short: {
    title: 'Singkatnya',
    points: [
      'Tidak ada iklan, tidak ada pelacak dari perusahaan lain, dan datamu tidak kami jual.',
      'Pesan dienkripsi di database kami, tetapi kuncinya kami pegang. For you tidak pernah memakainya.',
      'Penulis postingan melihat seberapa sering postingannya dilihat, bukan siapa yang melihat.',
      'Hapus akunmu, dan tidak ada yang bisa melihatnya. Setelah 30 hari akunnya hilang.',
    ],
  },
  parts: [
    {
      id: 'who-we-are',
      name: 'Siapa kami',
      text: [
        'Sunibgram adalah media sosial kampus yang dibuat mahasiswa, dan bukan bagian dari Universitas BINUS. Halaman ini menjelaskan apa yang kami lakukan dengan informasi tentangmu, menurut hukum Indonesia tentang data pribadi (UU No. 27 Tahun 2022). Ini berlaku untuk semua yang punya akun dan semua yang menulis ke kami.',
      ],
    },
    {
      id: 'what-we-collect',
      name: 'Apa yang kami simpan',
      text: [
        [
          '**Akunmu**: email BINUS, nama, username, fakultas, kampus, dan kata sandi. Kata sandi disimpan sebagai hash satu arah, jadi kami tidak bisa membacanya.',
          '**Yang kamu tambahkan ke profil**: foto dan bio. Tanggal lahir dan gender hanya kalau kamu mengisinya. Dua hal itu hanya kamu yang melihat, dan tidak kami pakai untuk hal lain.',
          '**Yang kamu buat**: postingan, balasan, polling, acara, komunitas, pesan, foto, dan file lain.',
          '**Yang kamu lakukan**: suka, simpan, repost, suara di polling, mengikuti, memblokir, membisukan, komunitas dan acara yang kamu ikuti, dan feed buatanmu.',
          '**Kapan kamu membaca percakapan.** Orang lain di dalamnya bisa melihat sampai mana kamu membaca.',
          '**Perubahan di profilmu**: nama, username, dan kampus yang lama dan yang baru, dengan tanggalnya.',
          '**Postingan yang kamu lihat.** Postingan mana yang ada di layarmu, berapa kali dan berapa detik, dan apakah dari sana kamu membuka profil penulisnya atau mengikutinya. Penulis hanya melihat jumlahnya dan di mana postingan itu dilihat, tidak pernah namamu.',
          '**Postingan yang kamu tandai Not interested.**',
          '**Laporan dan masukan** yang kamu kirim ke kami.',
          '**Kesalahan di situs.** Saat sebuah halaman rusak ketika kamu sedang masuk, halaman itu mengirim kepada kami pesan kesalahannya, alamat halamannya, dan nama browsermu.',
          '**Alamat IP-mu.** Kami memakainya paling lama sehari untuk menghentikan percobaan yang terlalu banyak. Alamat itu juga ada di email yang memberitahumu tentang login baru, bersama nama browsermu. Log server kami menyimpannya dalam beberapa kasus, misalnya saat seseorang menghapus acara atau admin memutuskan sesuatu.',
        ],
        'Satu cookie membuatmu tetap masuk. Kami tidak meminta kontak atau lokasimu, dan kami tidak mengikutimu di situs lain.',
      ],
    },
    {
      id: 'how-we-use-it',
      name: 'Kenapa kami boleh memakainya',
      text: [
        [
          '**Untuk memberi layanan yang kamu daftar**: menampilkan postinganmu ke orang yang tepat, mengirim pesanmu, memastikan kamu mahasiswa BINUS, dan mengirim email berisi kode serta peringatan tentang akunmu.',
          '**Karena kamu setuju**: tanggal lahir, gender, foto, dan bio. Persetujuan itu bisa kamu tarik kapan saja.',
          '**Karena kami membutuhkannya untuk menjalankan aplikasi yang aman dan berguna**: memilih urutan postingan di For you, menghitung berapa kali postingan dilihat, menghentikan spam dan penyalahgunaan, dan menjawab laporan.',
          '**Karena undang-undang mewajibkan kami.**',
        ],
        'For you memakai suka, simpanan, balasan, repost, dan orang yang kamu ikuti, fakultas, kampus, dan komunitasmu, serta postingan yang kamu lihat atau sembunyikan. Isi pesanmu tidak pernah dipakai. Kamu bisa membaca [cara kerja feed](/about/algorithm), atau memakai Following, yang menampilkan postingan terbaru duluan.',
        'Kami tidak menjual datamu. Di Sunibgram tidak ada iklan dan tidak ada pelacak dari perusahaan lain.',
      ],
    },
    {
      id: 'who-sees-what',
      name: 'Siapa melihat apa',
      text: [
        [
          '**Postingan publik** dan postingan di komunitas publik: semua yang punya akun.',
          '**Postingan di komunitas privat**: hanya anggotanya.',
          '**Akun privat**: hanya orang yang kamu setujui yang melihat postinganmu. Nama, username, foto, bio, fakultas, kampus, dan jumlah pengikutmu tetap terlihat oleh semua yang punya akun.',
          '**Pesan**: orang di percakapan itu.',
          '**Dokumen acara resmi**: semua yang bisa membuka acaranya.',
          '**Postingan 24 jam**: hanya kamu yang melihat siapa yang menyukainya, dan balasannya masuk sebagai pesan.',
          '**Admin Sunibgram**: nama dan emailmu di daftar akun, postingan dan profil yang dilaporkan, dan masukan. Tidak ada halaman tempat mereka bisa membaca pesan.',
        ],
      ],
    },
    {
      id: 'where',
      name: 'Di mana datamu',
      text: [
        [
          '**Foto, video, dan dokumen** disimpan oleh Tencent Cloud di Jakarta.',
          '**Selebihnya** ada di database kami sendiri, di server yang kami sewa dari perusahaan hosting.',
          '**Email** yang kami kirim kepadamu, dan yang kamu kirim ke kami, lewat Google. Email itu bisa disimpan di luar Indonesia.',
          '**GIF** di postingan dan pesan berasal dari KLIPY. Saat kamu mencari GIF, server kami meneruskan kata yang kamu cari, tanpa nama atau alamat IP-mu. Gambarnya dimuat langsung dari KLIPY, jadi KLIPY menerima alamat IP-mu saat kamu melihatnya.',
        ],
        'Perusahaan-perusahaan itu hanya kami beri yang mereka perlukan untuk hal tersebut. Kami memberikan data ke pihak berwenang hanya saat undang-undang memintanya.',
      ],
    },
    {
      id: 'security',
      name: 'Bagaimana kami melindunginya',
      text: [
        'Teks pesan dienkripsi di database kami. Kuncinya kami pegang, jadi ini bukan enkripsi end-to-end. File di pesan hanya terbuka lewat tautan yang bisa kedaluwarsa. Siapa pun yang punya tautan ke foto di postingan atau profil bisa membukanya.',
        'Kalau data pribadi bocor, kami memberi tahu orang yang bersangkutan dan pihak berwenang dalam 3 hari: data yang mana, kapan dan bagaimana terjadinya, dan apa yang kami lakukan.',
        'Menemukan masalah keamanan? Tulis ke [sunibgram@gmail.com](mailto:sunibgram@gmail.com) dengan subjek Security report, dan beri kami waktu untuk memperbaikinya sebelum kamu ceritakan ke orang lain.',
      ],
    },
    {
      id: 'retention',
      name: 'Berapa lama kami menyimpannya',
      text: [
        [
          '**Akunmu dan yang kamu buat**: sampai kamu menghapusnya.',
          '**Postingan yang kamu lihat**: 30 hari setelah terakhir kali kamu melihatnya. Jumlah totalnya tetap ada tanpa namamu.',
          '**Kode lewat email**: berlaku 10 menit, dan kami hapus seminggu kemudian.',
          '**Log server**: ukurannya tetap. Baris yang paling lama hilang saat sudah penuh.',
        ],
        '**Saat kamu menghapus akun**, sejak saat itu tidak ada yang bisa melihatnya. Setelah 30 hari kami menghapusnya bersama postingan, pesan, foto, dan filemu, dan kami mengirim email bahwa itu sudah selesai. Kalau kamu masuk dalam 30 hari itu, akunnya tetap ada. Yang tersisa: balasan yang ditulis orang lain kepadamu, komunitas yang punya anggota lain, dan laporan tentangmu atau yang kamu tulis, tanpa hubungan ke akunmu.',
      ],
    },
    {
      id: 'your-controls',
      name: 'Hakmu',
      text: [
        [
          '**Melihat dan membetulkan** profilmu di Edit profile dan di Settings.',
          '**Mendapat salinan** datamu dalam file yang bisa dibaca komputer.',
          '**Menarik persetujuanmu** untuk tanggal lahir atau gender. Kami akan menghapusnya.',
          '**Membatasi atau menolak** apa yang kami lakukan dengan datamu, misalnya urutan postingan di For you.',
          '**Menghapus** postingan, membatalkan pesan, atau menghapus akunmu di Settings, bagian Account.',
          '**Mengadu** ke lembaga pelindungan data pribadi, atau ke pengadilan, kalau menurutmu kami melanggar hukum.',
        ],
        'Untuk hal yang tidak ada tombolnya, tulis ke [sunibgram@gmail.com](mailto:sunibgram@gmail.com) dari email BINUS-mu. Kami menjawab dalam 3 hari. Tulis juga ke kami kalau kamu tidak mau menunggu 30 hari setelah menghapus akun.',
      ],
    },
    {
      id: 'age',
      name: 'Kalau kamu belum 18 tahun',
      text: [
        'Minta persetujuan orang tua atau wali sebelum membuat akun. Mereka bisa menulis ke kami untuk melihat atau menghapus datamu.',
      ],
    },
    {
      id: 'changes',
      name: 'Saat halaman ini berubah',
      text: [
        'Kami mengganti tanggal di atas. Kalau perubahannya penting untukmu, kami mengirim email sebelum perubahan itu berlaku.',
      ],
    },
  ],
};
