-- What a new app needs before the first student signs up. An admin can change most of it later.

INSERT INTO roles (name) VALUES ('user'), ('lecturer'), ('admin');

INSERT INTO faculties (faculty_name) VALUES
    ('BINUS ASO School of Engineering'),
    ('BINUS Business School'),
    ('BINUS GRADUATE PROGRAM'),
    ('BINUS ONLINE'),
    ('Doctor of Computer Science'),
    ('Faculty of Digital Communication and Hotel and Tourism'),
    ('Faculty of Engineering'),
    ('Faculty of Humanities'),
    ('School of Accounting'),
    ('School of Computer Science'),
    ('School of Computing and Creative Arts'),
    ('School of Design'),
    ('School of Information Systems');

INSERT INTO faculty_locations (name, address, region, is_all_regions, sort_order) VALUES
    ('All Regions', '', 'All', true, -1),
    ('BINUS Kemanggisan', 'Kebon Jeruk, Jakarta Barat', 'Jabodetabek', false, 1),
    ('BINUS Senayan', 'Senayan, Jakarta Selatan', 'Jabodetabek', false, 2),
    ('BINUS Alam Sutera', 'Alam Sutera, Kota Tangerang', 'Jabodetabek', false, 3),
    ('BINUS Bekasi', 'Summarecon Bekasi, Bekasi Utara', 'Jabodetabek', false, 4),
    ('BINUS Bandung', 'Pasirkaliki, Kota Bandung', 'Jawa & Luar Jabodetabek', false, 5),
    ('BINUS Semarang', 'Semarang Barat, Kota Semarang', 'Jawa & Luar Jabodetabek', false, 6),
    ('BINUS Malang', 'Araya, Kabupaten Malang', 'Jawa & Luar Jabodetabek', false, 7),
    ('BINUS Medan', 'Kesawan, Kota Medan', 'Sumatra (Medan)', false, 8);

INSERT INTO categories (name) VALUES
    ('Academic'), ('Arts'), ('Career'), ('Gaming'), ('Social'), ('Sports'), ('Student Life'), ('Technology'), ('Volunteering');

INSERT INTO violations (name, description) VALUES
    ('Spam', 'The same thing again and again, or an ad'),
    ('Harassment', 'Attacks or bullies someone'),
    ('Hate Speech', 'Attacks people for who they are'),
    ('Misinformation', 'Says something false as if it were true'),
    ('Nudity/Sexual Content', 'Shows nudity or sex'),
    ('Violence', 'Threatens or shows harm'),
    ('Copyright Infringement', 'Uses work that belongs to someone else'),
    ('Other', 'None of these');
