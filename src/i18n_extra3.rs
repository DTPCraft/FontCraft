//! Words for importing font libraries made by other apps and previewing subfolders, in the same language order as `i18n::LANGS`.

pub const N4: usize = 6;

pub const EXTRA3: [&[&str; N4]; 25] = [
    &["Import Library…", "Choose a font library made by another app, or its folder: its font lists and their order are kept.", "Subfolders", "In the main folder", "No subfolders with fonts", "Import Library"],
    &["Importar biblioteca…", "Elige una biblioteca de fuentes de otra app o su carpeta: se conservan sus listas y su orden.", "Subcarpetas", "En la carpeta principal", "No hay subcarpetas con fuentes", "Importar biblioteca"],
    &["Importer une bibliothèque…", "Choisissez une bibliothèque de polices d’une autre app ou son dossier : ses listes et leur ordre sont conservés.", "Sous-dossiers", "Dans le dossier principal", "Aucun sous-dossier avec des polices", "Importer la bibliothèque"],
    &["Bibliothek importieren …", "Wähle eine Schriftbibliothek einer anderen App oder ihren Ordner: Listen und Reihenfolge bleiben erhalten.", "Unterordner", "Im Hauptordner", "Keine Unterordner mit Schriften", "Bibliothek importieren"],
    &["Importa libreria…", "Scegli una libreria di font di un’altra app o la sua cartella: elenchi e ordine vengono mantenuti.", "Sottocartelle", "Nella cartella principale", "Nessuna sottocartella con font", "Importa libreria"],
    &["Importar biblioteca…", "Escolha uma biblioteca de fontes de outro app ou a pasta dela: as listas e a ordem são mantidas.", "Subpastas", "Na pasta principal", "Nenhuma subpasta com fontes", "Importar biblioteca"],
    &["Bibliotheek importeren…", "Kies een lettertypebibliotheek van een andere app of de map ervan: lijsten en volgorde blijven behouden.", "Submappen", "In de hoofdmap", "Geen submappen met lettertypen", "Bibliotheek importeren"],
    &["Importera bibliotek…", "Välj ett typsnittsbibliotek från en annan app eller dess mapp: listor och ordning behålls.", "Undermappar", "I huvudmappen", "Inga undermappar med typsnitt", "Importera bibliotek"],
    &["Importér bibliotek…", "Vælg et skrifttypebibliotek fra en anden app eller dets mappe: lister og rækkefølge bevares.", "Undermapper", "I hovedmappen", "Ingen undermapper med skrifttyper", "Importér bibliotek"],
    &["Importer bibliotek …", "Velg et skriftbibliotek fra en annen app eller mappen dets: lister og rekkefølge beholdes.", "Undermapper", "I hovedmappen", "Ingen undermapper med skrifter", "Importer bibliotek"],
    &["Tuo kirjasto…", "Valitse toisen sovelluksen fonttikirjasto tai sen kansio: luettelot ja järjestys säilyvät.", "Alikansiot", "Pääkansiossa", "Ei fontteja sisältäviä alikansioita", "Tuo kirjasto"],
    &["Importuj bibliotekę…", "Wybierz bibliotekę czcionek z innej aplikacji lub jej folder: listy i ich kolejność zostaną zachowane.", "Podfoldery", "W folderze głównym", "Brak podfolderów z czcionkami", "Importuj bibliotekę"],
    &["Importovat knihovnu…", "Vyberte knihovnu písem z jiné aplikace nebo její složku: seznamy i jejich pořadí zůstanou zachovány.", "Podsložky", "V hlavní složce", "Žádné podsložky s písmy", "Importovat knihovnu"],
    &["Kitaplığı içe aktar…", "Başka bir uygulamanın yazı tipi kitaplığını ya da klasörünü seçin: listeler ve sıraları korunur.", "Alt klasörler", "Ana klasörde", "Yazı tipi içeren alt klasör yok", "Kitaplığı içe aktar"],
    &["Importă bibliotecă…", "Alege o bibliotecă de fonturi din altă aplicație sau dosarul ei: listele și ordinea lor se păstrează.", "Subdosare", "În dosarul principal", "Niciun subdosar cu fonturi", "Importă biblioteca"],
    &["Könyvtár importálása…", "Válassz egy másik alkalmazás betűtípus-könyvtárát vagy a mappáját: a listák és sorrendjük megmarad.", "Almappák", "A fő mappában", "Nincs betűtípust tartalmazó almappa", "Könyvtár importálása"],
    &["Εισαγωγή βιβλιοθήκης…", "Επιλέξτε μια βιβλιοθήκη γραμματοσειρών άλλης εφαρμογής ή τον φάκελό της: οι λίστες και η σειρά τους διατηρούνται.", "Υποφάκελοι", "Στον κύριο φάκελο", "Κανένας υποφάκελος με γραμματοσειρές", "Εισαγωγή βιβλιοθήκης"],
    &["Импортировать библиотеку…", "Выберите библиотеку шрифтов другого приложения или её папку: списки и их порядок сохранятся.", "Подпапки", "В основной папке", "Нет подпапок со шрифтами", "Импортировать библиотеку"],
    &["Імпортувати бібліотеку…", "Виберіть бібліотеку шрифтів іншої програми або її папку: списки та їх порядок збережуться.", "Підпапки", "В основній папці", "Немає підпапок зі шрифтами", "Імпортувати бібліотеку"],
    &["Impor pustaka…", "Pilih pustaka font dari aplikasi lain atau foldernya: daftar dan urutannya dipertahankan.", "Subfolder", "Di folder utama", "Tidak ada subfolder berisi font", "Impor pustaka"],
    &["Nhập thư viện…", "Chọn một thư viện phông của ứng dụng khác hoặc thư mục của nó: các danh sách và thứ tự được giữ nguyên.", "Thư mục con", "Trong thư mục chính", "Không có thư mục con chứa phông", "Nhập thư viện"],
    &["导入字体库…", "选择其他应用的字体库或其文件夹：其中的列表及顺序都会保留。", "子文件夹", "在主文件夹中", "没有包含字体的子文件夹", "导入字体库"],
    &["匯入字體庫…", "選擇其他 App 的字體庫或其資料夾：其中的列表及順序都會保留。", "子資料夾", "在主資料夾中", "沒有包含字體的子資料夾", "匯入字體庫"],
    &["ライブラリを読み込む…", "ほかのアプリのフォントライブラリまたはそのフォルダを選ぶと、リストと並び順が保たれます。", "サブフォルダ", "メインフォルダ内", "フォントを含むサブフォルダはありません", "ライブラリを読み込む"],
    &["보관함 가져오기…", "다른 앱의 서체 보관함이나 그 폴더를 고르세요. 목록과 순서가 유지됩니다.", "하위 폴더", "기본 폴더", "서체가 있는 하위 폴더 없음", "보관함 가져오기"],
];
