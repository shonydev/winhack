//! Remaining Topbar page sections: buttons, widgets, windows/notifications, screenshots, clock, and links.

use super::{clock_format, preview, read_opt, sections::{ch, ch_h, preview_pair, sw, sw_h}};
use crate::*;

pub(super) fn rows_for(view: super::cards::TopbarView) -> Vec<Row> {
    use super::cards::TopbarView as V;
    match view {
        V::Buttons => buttons_rows(),
        V::Windows => windows_rows(),
        V::Shots => shot_rows(),
        V::Clock => clock_rows(),
        V::More => more_rows(),
        V::BarMenu => super::barmenu_ui::rows(),
        _ => Vec::new(),
    }
}

fn head(s: &str) -> Row { Row::Header(s.into()) }

fn buttons_rows() -> Vec<Row> {
    let mut v = Vec::new();
    preview_pair(&mut v, 3);
    v.extend([
        head(t!("Расположение", "Layout", zh: "布局", tw: "配置", es: "Disposición", ja: "配置", pt: "Layout", uk: "Розташування")),
        sw::<10>(t!("Пуск перед поиском и задачами", "Start before Search and Task View", ja: "スタートを検索とタスク ビューの前に", pt: "Iniciar antes da Pesquisa e da Visão de Tarefas", zh: "开始按钮在搜索和任务视图之前", es: "Inicio antes de Buscar y Vista de tareas", tw: "「開始」按鈕位於「搜尋」和「工作檢視」之前", uk: "Пуск перед пошуком і завданнями")),
        sw::<11>(t!("Не группировать окна (показывать заголовки)", "Never combine buttons (show labels)", ja: "ボタンを結合しない（ラベル表示）", pt: "Nunca combinar botões (mostrar títulos)", zh: "不合并任务栏按钮（显示标题）", es: "No combinar botones (mostrar títulos)", tw: "不合併工作列按鈕（顯示標籤）", uk: "Не групувати кнопки (показувати заголовки)")),
        Row::PowerOrder,
        sw::<67>(t!("Кнопки перезагрузки и выключения", "Show power buttons", ja: "再起動とシャットダウンのボタン", pt: "Mostrar botões de energia", zh: "显示重启和关机按钮", es: "Mostrar botones de energía", tw: "顯示電源按鈕", uk: "Кнопки перезавантаження та вимкнення")),
        head(t!("Меню Пуск", "Start menu", zh: "开始菜单", tw: "開始功能表", es: "Menú Inicio", ja: "スタート メニュー", pt: "Menu Iniciar", uk: "Меню Пуск")),
        sw_h::<12>(t!("Скрывать пустую строку поиска в Пуске", "Hide empty search box in Start", ja: "スタートの空の検索欄を隠す", pt: "Ocultar caixa de pesquisa vazia no Iniciar", zh: "隐藏开始菜单空搜索框", es: "Ocultar búsqueda vacía en Inicio", tw: "隱藏開始功能表空白搜尋框", uk: "Приховувати порожній пошук у Пуску"),
            t!("Появляется автоматически при вводе", "Appears automatically when you start typing", zh: "输入时自动显示", tw: "輸入時自動顯示", es: "Aparece automáticamente al escribir", ja: "入力を始めると自動で表示されます", pt: "Aparece automaticamente ao digitar", uk: "З’являється автоматично під час введення")),
        sw::<13>(t!("Закреплённые приложения в Пуске", "Pinned apps in Start", ja: "スタートのピン留め済みアプリ", pt: "Aplicativos fixados no Iniciar", zh: "开始菜单中的固定应用", es: "Aplicaciones ancladas en Inicio", tw: "開始功能表中的釘選應用程式", uk: "Закріплені програми в меню «Пуск»")),
        sw::<17>(t!("Баннер магазина модов в Пуске", "Mod store banner in Start", ja: "スタートの MOD ストア バナー", pt: "Faixa da loja de mods no Iniciar", zh: "开始菜单里的模组商店横幅", es: "Banner de la tienda de mods en Inicio", tw: "「開始」功能表中的模組商店橫幅", uk: "Банер крамниці модів у Пуску")),
        sw_h::<18>(t!("Пуск плиткой, как в Windows 11", "Start as a grid (Windows 11 style)", ja: "スタートをグリッド表示 (Windows 11 風)", pt: "Iniciar em grade (Windows 11)", zh: "开始菜单网格布局 (Windows 11)", es: "Inicio en cuadrícula (Windows 11)", tw: "格狀開始功能表 (Windows 11)", uk: "Пуск плиткою (Windows 11)"),
            t!("Плитка закреплённых приложений вместо списка", "Grid layout for pinned apps instead of a list", zh: "以网格显示固定应用", tw: "以格狀顯示釘選應用程式", es: "Cuadrícula para apps ancladas", ja: "ピン留めアプリをグリッドで表示", pt: "Grade para apps fixados", uk: "Плитка закріплених програм")),
        ch_h::<14>(t!("Недавние приложения в Пуске", "Recent apps in Start", zh: "开始菜单的最近应用", es: "Aplicaciones recientes en Inicio", tw: "開始功能表的最近應用程式", uk: "Нещодавні програми в Пуску"),
            t!("Только из Пуска WinRust; выключение очищает историю", "Only apps launched from WinRust Start; turning off clears history", zh: "仅记录从此菜单打开的应用；关闭时清空", tw: "僅記錄從此選單開啟的應用；關閉時清除", es: "Solo apps abiertas desde este Inicio; apagar borra el historial", ja: "このスタートから開いたアプリのみ（オフで履歴消去）", pt: "Só apps abertos deste Iniciar; desligar limpa o histórico", uk: "Лише з Пуску WinRust; вимкнення очищує історію")),
        sw_h::<19>(t!("Список приложений как в Windows", "App list like Windows' Start", ja: "Windows と同じアプリ一覧", pt: "Lista de apps como no Windows", zh: "应用列表与 Windows 一致", es: "Lista de apps como en Windows", tw: "與 Windows 一致的應用程式清單", uk: "Список програм як у Windows"),
            t!("Скрывает лишние папки, справки и деинсталляторы", "Hides extra Start folders, manuals and uninstallers", zh: "隐藏多余的文件夹、说明文档与卸载项", tw: "隱藏多餘的資料夾、說明與解除安裝項目", es: "Oculta carpetas, manuales y desinstaladores", ja: "余分なフォルダー・説明書・アンインストーラーを隠す", pt: "Oculta pastas extras, manuais e desinstaladores", uk: "Ховає зайві теки, довідки й деінсталятори")),
        head(t!("Кнопки панели", "Taskbar buttons", zh: "任务栏按钮", tw: "工作列按鈕", es: "Botones de la barra", ja: "バーのボタン", pt: "Botões da barra", uk: "Кнопки панелі")),
        sw::<14>(t!("Поиск", "Search", ja: "検索", pt: "Pesquisa", zh: "搜索", es: "Buscar", tw: "搜尋", uk: "Пошук")),
    ]);
    if read_opt("topbar-no-search.txt") == 0 {
        v.push(sw::<15>(t!("Широкое поле поиска", "Wide search field", ja: "幅の広い検索ボックス", pt: "Campo de pesquisa largo", zh: "宽搜索框", es: "Campo de búsqueda ancho", tw: "寬搜尋方塊", uk: "Широке поле пошуку")));
    }
    v.extend([
        sw::<16>(t!("Представление задач", "Task View", ja: "タスク ビュー", pt: "Visão de Tarefas", zh: "任务视图", es: "Vista de tareas", tw: "工作檢視", uk: "Подання завдань")),
        sw::<25>(t!("Корзина на панели", "Recycle Bin button", ja: "ごみ箱ボタン", pt: "Botão da Lixeira", zh: "回收站按钮", es: "Botón de la Papelera", tw: "資源回收筒按鈕", uk: "Кошик на панелі")),
        sw_h::<26>(t!("Подсказки клавиш в меню панели", "Shortcut hints in bar menu", ja: "バーメニューにショートカット表示", pt: "Dicas de atalhos no menu da barra", zh: "任务栏菜单显示快捷键提示", es: "Atajos en el menú de la barra", tw: "工作列選單顯示快速鍵提示", uk: "Підказки клавіш у меню панелі"),
            t!("Показывает Win+D и другие сочетания по ПКМ на панели", "Shows Win+D and others inside the bar right-click menu", zh: "在右键任务栏菜单中显示 Win+D 等", tw: "在工作列右鍵選單中顯示 Win+D 等", es: "Muestra Win+D y otros en el menú contextual de la barra", ja: "右クリックメニュー内に Win+D などを表示", pt: "Mostra Win+D e outros no menu de clique direito", uk: "Показує Win+D та інші сполучення по ПКМ")),
        head(t!("Системный трей", "System tray", zh: "系统托盘", tw: "系統匣", es: "Bandeja del sistema", ja: "システム トレイ", pt: "Bandeja do sistema", uk: "Системний трей")),
        sw::<20>(t!("Число непрочитанных у Discord", "Discord's unread count", ja: "Discord の未読数", pt: "Contagem de não lidas do Discord", zh: "Discord 未读数", es: "Contador de no leídos de Discord", tw: "Discord 未讀數", uk: "Кількість непрочитаних у Discord")),
        sw::<21>(t!("Сенсорная клавиатура", "Touch keyboard", ja: "タッチ キーボード", pt: "Teclado virtual", zh: "触摸键盘", es: "Teclado táctil", tw: "觸控式鍵盤", uk: "Сенсорна клавіатура")),
        sw::<22>(t!("Раскладка клавиатуры (РУС, ENG…)", "Keyboard layout label (ENG, DEU…)", ja: "キーボード レイアウトの表示 (ENG、DEU…)", pt: "Indicador do layout do teclado (POR, ENG…)", zh: "键盘布局标识（中、ENG…）", es: "Indicador de distribución del teclado (ESP, ENG…)", tw: "鍵盤配置標示 (中、ENG…)", uk: "Розкладка клавіатури (УКР, ENG…)")),
    ]);
    let both_off = read_opt("topbar-no-network.txt") != 0 && read_opt("topbar-no-sound.txt") != 0;
    let qhint = if both_off {
        t!("Оба скрыты: «Быстрые параметры» в ПКМ-меню и по Win+A", "Both hidden: Quick settings stays in bar menu or Win+A", zh: "两者皆隐藏：快速设置仍在右键菜单或 Win+A", tw: "兩者皆隱藏：快速設定仍在右鍵選單或 Win+A", es: "Ambos ocultos: Configuración rápida sigue en el menú o Win+A", ja: "両方非表示: クイック設定は右クリックまたは Win+A", pt: "Ambos ocultos: Configurações rápidas seguem no menu ou Win+A", uk: "Обидва приховані: «Швидкі параметри» в меню ПКМ або Win+A")
    } else {
        t!("Другой значок тоже открывает «Быстрые параметры» (Win+A)", "The other icon still opens Quick settings (Win+A)", zh: "另一个图标仍可打开快速设置 (Win+A)", tw: "另一個圖示仍可開啟快速設定 (Win+A)", es: "El otro icono sigue abriendo Configuración rápida (Win+A)", ja: "もう一方のアイコンからもクイック設定を開けます", pt: "O outro ícone ainda abre Configurações rápidas (Win+A)", uk: "Інший значок теж відкриває «Швидкі параметри» (Win+A)")
    };
    v.extend([
        sw_h::<23>(t!("Значок сети", "Network icon", ja: "ネットワーク アイコン", pt: "Ícone de rede", zh: "网络图标", es: "Icono de red", tw: "網路圖示", uk: "Значок мережі"), qhint),
        sw_h::<58>(t!("Значок звука", "Sound icon", ja: "音量アイコン", pt: "Ícone de som", zh: "声音图标", es: "Icono de sonido", tw: "音效圖示", uk: "Значок звуку"), qhint),
    ]);
    v.extend([
        sw_h::<24>(t!("Шестерёнка", "Settings gear", ja: "設定の歯車", pt: "Engrenagem", zh: "设置齿轮", es: "Engranaje de configuración", tw: "設定齒輪圖示", uk: "Шестірня"),
            t!("Параметры также доступны по ПКМ на панели", "Also available from right-click on the bar", zh: "右键任务栏也可打开设置", tw: "在工作列按右鍵也可開啟設定", es: "También disponible con clic derecho en la barra", ja: "バーの右クリックからも開けます", pt: "Também disponível no clique direito da barra", uk: "Також є по ПКМ на панелі")),
        sw::<62>(t!("Все значки трея на панели", "Every tray icon on the bar", ja: "すべてのトレイ アイコンを表示", pt: "Todos os ícones da bandeja na barra", zh: "在任务栏显示所有托盘图标", es: "Todos los iconos de la bandeja en la barra", tw: "在工作列顯示所有系統匣圖示", uk: "Усі значки трею на панелі")),
        Row::Hint(Box::new(Row::Item(t!("Скрытые значки трея", "Hidden tray icons", ja: "非表示のトレイアイコン", pt: "Ícones ocultos da bandeja", zh: "隐藏的托盘图标", es: "Iconos ocultos de la bandeja", tw: "隱藏的通知列圖示", uk: "Приховані значки трея").into(), String::new(), Cmd::BarAction(3))),
            t!("По одному имени exe или GUID на строку (topbar-hide-tray-icons.txt)", "One exe name or GUID per line (topbar-hide-tray-icons.txt)", zh: "每行一个 exe 名或 GUID（topbar-hide-tray-icons.txt）", tw: "每行一個 exe 名稱或 GUID（topbar-hide-tray-icons.txt）", es: "Un exe o GUID por línea (topbar-hide-tray-icons.txt)", ja: "1行ごとに exe 名または GUID", pt: "Um nome exe ou GUID por linha", uk: "По одному імені exe або GUID на рядок").into()),
        head(t!("Системные сочетания", "Shortcuts & defaults", zh: "快捷键与默认", tw: "快速鍵與預設", es: "Atajos y predeterminados", ja: "ショートカットと既定", pt: "Atalhos e padrões", uk: "Сполучення й типові")),
        sw::<65>(t!("Win+I открывает Параметры Windows", "Win+I opens Windows Settings", ja: "Win+I で Windows 設定を開く", pt: "Win+I abre Configurações do Windows", zh: "Win+I 打开 Windows 设置", es: "Win+I abre Configuración de Windows", tw: "Win+I 開啟 Windows 設定", uk: "Win+I відкриває Параметри Windows")),
        sw::<66>(t!("Win+D: только основной монитор", "Win+D: primary monitor only", ja: "Win+D: メインモニターのみ", pt: "Win+D: apenas monitor principal", zh: "Win+D：仅主显示器", es: "Win+D: solo monitor principal", tw: "Win+D：僅主要顯示器", uk: "Win+D: лише основний монітор")),
        head(t!("Показатели производительности", "Performance widgets", zh: "性能小组件", tw: "效能小工具", es: "Widgets de rendimiento", ja: "パフォーマンス ウィジェット", pt: "Widgets de desempenho", uk: "Показники продуктивності")),
        ch::<13>(t!("Загрузка процессора", "Processor load", ja: "CPU 使用率", pt: "Uso do processador", zh: "处理器占用", es: "Carga del procesador", tw: "處理器使用率", uk: "Завантаження процесора")),
        sw::<27>(t!("Занятая память", "Memory in use", ja: "メモリ使用率", pt: "Memória em uso", zh: "内存占用", es: "Memoria en uso", tw: "記憶體使用率", uk: "Зайнята пам'ять")),
        sw::<28>(t!("Загрузка видеокарты", "Graphics card load", ja: "GPU 使用率", pt: "Uso da placa de vídeo", zh: "显卡占用", es: "Carga de la GPU", tw: "GPU 使用率", uk: "Завантаження відеокарти")),
        sw::<29>(t!("Скорость сети", "Network speed", ja: "ネットワーク速度", pt: "Velocidade da rede", zh: "网速", es: "Velocidad de red", tw: "網路速度", uk: "Швидкість мережі")),
        sw_h::<30>(t!("CPU и RAM в одной кнопке", "Compact CPU and RAM", ja: "CPU と RAM を 1 枚に", pt: "CPU e RAM compactos", zh: "CPU 与 RAM 合并", es: "CPU y RAM compactos", tw: "CPU 與 RAM 合併", uk: "CPU і RAM в одній кнопці"),
            t!("Одна кнопка: процессор над памятью", "One button: CPU stacked over RAM", zh: "合并为一个按钮：CPU 在上，RAM 在下", tw: "合併為單一按鈕：CPU 在上，RAM 在下", es: "Un botón: CPU sobre RAM", ja: "1つのボタンにCPUとRAMを上下表示", pt: "Um botão: CPU acima da RAM", uk: "Одна кнопка: процесор над пам'яттю")),
    ]);
    v
}

fn windows_rows() -> Vec<Row> {
    let mut v = vec![
        head(t!("Окна и прилипание", "Windows & snapping", zh: "窗口与贴靠", tw: "視窗與貼齊", es: "Ventanas y acoplamiento", ja: "ウィンドウとスナップ", pt: "Janelas e encaixe", uk: "Вікна та прилипання")),
        sw::<31>(t!("Прилипание к краям экрана", "Drag a window to an edge to snap it", ja: "画面の端へドラッグしてスナップ", pt: "Arrastar à borda para encaixar", zh: "拖到屏幕边缘贴靠窗口", es: "Arrastrar al borde para acoplar", tw: "拖曳至螢幕邊緣貼齊視窗", uk: "Прилипання до країв екрана")),
        sw::<69>(t!("Прилипают к краям экрана и друг к другу", "Snap to screen edges and to each other", ja: "画面の端や他のウィンドウに吸着", pt: "Grudam nas bordas e umas nas outras", zh: "吸附到屏幕边缘和其他窗口", es: "Ajustar a los bordes y entre sí", tw: "貼齊螢幕邊緣與其他視窗", uk: "Прилипають до країв екрана й одне до одного")),
        head(t!("Несколько мониторов", "Multiple monitors", zh: "多显示器", tw: "多顯示器", es: "Varios monitores", ja: "マルチモニター", pt: "Vários monitores", uk: "Кілька моніторів")),
        sw::<68>(t!("Панель на каждом мониторе", "A bar on every monitor", ja: "すべてのモニターにバー", pt: "Uma barra em cada monitor", zh: "每个显示器显示任务栏", es: "Una barra en cada monitor", tw: "每個顯示器顯示工作列", uk: "Панель на кожному моніторі")),
        sw::<32>(t!("Только окна своего монитора", "Each bar shows only its monitor's windows", ja: "各バーはそのモニターのウィンドウだけ表示", pt: "Cada barra mostra só as janelas do monitor", zh: "每个任务栏仅显示本显示器窗口", es: "Cada barra muestra solo las ventanas de su monitor", tw: "每個工作列僅顯示該顯示器視窗", uk: "Лише вікна свого монітора")),
        sw::<33>(t!("Кнопка «Пуск» на других мониторах", "Start button on other monitors", ja: "他のモニターのスタート ボタン", pt: "Botão Iniciar nos outros monitores", zh: "其他显示器上的“开始”按钮", es: "Botón Inicio en los demás monitores", tw: "其他顯示器上的「開始」按鈕", uk: "Кнопка «Пуск» на інших моніторах")),
        sw::<34>(t!("Закреплённые приложения на других мониторах", "Unopened pinned apps on other monitors", ja: "他のモニターの未起動ピン留めアプリ", pt: "Apps fixados não abertos em outros monitores", zh: "其他显示器上未打开的固定应用", es: "Apps ancladas sin abrir en otros monitores", tw: "其他顯示器上未開啟的釘選應用程式", uk: "Закріплені програми на інших моніторах")),
        sw::<35>(t!("Трей и скрытые значки на других мониторах", "Tray & overflow on other monitors", ja: "他のモニターのトレイとオーバーフロー", pt: "Bandeja e excedentes em outros monitores", zh: "其他显示器上的托盘和溢出区", es: "Bandeja y desbordamiento en otros monitores", tw: "其他顯示器的系統匣與溢位區", uk: "Трей і приховані значки на інших моніторах")),
        sw::<36>(t!("Часы на других мониторах", "Clock on other monitors", ja: "他のモニターの時計", pt: "Relógio nos outros monitores", zh: "其他显示器上的时钟", es: "Reloj en los demás monitores", tw: "其他顯示器上的時鐘", uk: "Годинник на інших моніторах")),
        head(t!("Клики и мышь", "Clicks & mouse", zh: "点击与鼠标", tw: "按一下與滑鼠", es: "Clics y ratón", ja: "クリックとマウス", pt: "Cliques e mouse", uk: "Кліки та миша")),
        ch::<17>(t!("Клик по группе окон", "Grouped icon click", ja: "グループアイコンのクリック", pt: "Clique em ícone agrupado", zh: "点击分组图标", es: "Clic en icono agrupado", tw: "按一下群組圖示", uk: "Клацання по групі вікон")),
        sw_h::<37>(t!("Превью по клику на группу", "Clicking a multi-window button shows previews", ja: "複数ウィンドウのボタンでプレビュー表示", pt: "Clicar em botão com várias janelas mostra prévias", zh: "点击多窗口按钮时显示预览", es: "Clic en botón con varias ventanas muestra vistas previas", tw: "按一下多視窗按鈕時顯示預覽", uk: "Прев’ю при кліку на групу"),
            t!("Работает, если выбран режим «Обычно (превью)»", "Applies when Grouped icon click is Default", zh: "仅在“默认（预览）”模式生效", tw: "僅在「預設（預覽）」模式生效", es: "Se aplica en modo Por defecto", ja: "「既定 (プレビュー)」選択時のみ", pt: "Aplica-se no modo Padrão", uk: "Працює в режимі «Типово (прев’ю)»")),
        ch::<16>(t!("Задержка превью и подсказок", "Delay before previews and tips", ja: "プレビューとヒントの遅延", pt: "Atraso de prévias e dicas", zh: "预览和提示延迟", es: "Retraso de vistas previas y sugerencias", tw: "預覽與提示延遲", uk: "Затримка прев’ю й підказок")),
        ch::<18>(t!("Средний клик по кнопке", "Middle click on a button", ja: "ボタンの中クリック", pt: "Clique do meio num botão", zh: "中键点击按钮", es: "Clic central en un botón", tw: "在按鈕上按中鍵", uk: "Середній клік по кнопці")),
        sw::<38>(t!("Колесо мыши сворачивает и разворачивает окно", "Wheel over button minimizes/maximizes", ja: "ボタン上のホイールで最小化・最大化", pt: "Roda sobre o botão minimiza/maximiza", zh: "按钮上滚动滚轮最小化/最大化", es: "Rueda sobre botón minimiza/maximiza", tw: "按鈕上捲動滾輪最小化/最大化", uk: "Коліщатко над кнопкою згортає/розгортає")),
        ch_h::<19>(t!("Отмена перетаскивания", "Cancel a drag", ja: "ドラッグの取り消し", pt: "Cancelar um arrasto", zh: "取消拖拽", es: "Cancelar un arrastre", tw: "取消拖曳", uk: "Скасування перетягування"),
            t!("Когда объект удерживается над панелью", "While dragging an item over the taskbar", zh: "将项目拖到任务栏上方时", tw: "將項目拖曳至工作列上方時", es: "Al arrastrar un elemento sobre la barra", ja: "バー上にドラッグしている間", pt: "Ao arrastar um item sobre a barra", uk: "Коли об’єкт утримується над панеллю")),
        sw::<39>(t!("«Завершить процесс» в меню значка", "End process in the app menu", ja: "アプリのメニューに「プロセスを終了」", pt: "Finalizar processo no menu do app", zh: "应用菜单中显示“结束进程”", es: "Finalizar proceso en el menú de la app", tw: "應用程式功能表顯示「結束處理程序」", uk: "«Завершити процес» у меню значка")),
        head("Alt+Tab"),
        sw::<63>(t!("Только окна своего монитора в Alt+Tab", "Alt+Tab shows only its monitor's windows", ja: "Alt+Tab はそのモニターのウィンドウだけ", pt: "Alt+Tab só janelas do monitor", zh: "Alt+Tab 仅显示本显示器窗口", es: "Alt+Tab solo ventanas de su monitor", tw: "Alt+Tab 僅顯示目前顯示器視窗", uk: "Alt+Tab лише вікна свого монітора")),
        sw::<40>(t!("Крупные карточки Alt+Tab", "Large Alt+Tab cards", ja: "Alt+Tab のカードを大きく", pt: "Cartões grandes no Alt+Tab", zh: "Alt+Tab 大卡片", es: "Tarjetas grandes en Alt+Tab", tw: "大型 Alt+Tab 卡片", uk: "Великі картки Alt+Tab")),
        sw::<41>(t!("Выбор окна наведением мыши", "Hovering picks a window in Alt+Tab", ja: "Alt+Tab でポインターを重ねて選択", pt: "Passar o mouse seleciona no Alt+Tab", zh: "Alt+Tab 悬停选中窗口", es: "Pasar el ratón elige en Alt+Tab", tw: "Alt+Tab 滑鼠停留選取視窗", uk: "Вибір вікна наведенням у Alt+Tab")),
        head(t!("Уведомления", "Notifications", zh: "通知", tw: "通知", es: "Notificaciones", ja: "通知", pt: "Notificações", uk: "Сповіщення")),
        sw_h::<42>(t!("Уведомления WinRust у часов", "Show WinRust notifications", ja: "WinRust の通知を表示", pt: "Mostrar notificações do WinRust", zh: "显示 WinRust 通知", es: "Mostrar notificaciones de WinRust", tw: "顯示 WinRust 通知", uk: "Сповіщення WinRust біля годинника"),
            t!("Используется, когда Проводник Windows не запущен", "Used when Windows Explorer isn't running", zh: "仅在未运行 Windows 资源管理器时使用", tw: "在未執行 Windows 檔案總管時使用", es: "Se usa cuando no se ejecuta el Explorador", ja: "エクスプローラー非実行時に使用", pt: "Usado quando o Explorer não está ativo", uk: "Коли Провідник Windows не запущено")),
    ];
    if read_opt("topbar-no-toasts.txt") == 0 && preview::has_battery() {
        v.push(sw_h::<43>(t!("Предупреждать о низком заряде батареи", "Warn when the battery is low", ja: "バッテリー残量が少ないときに警告", pt: "Avisar quando a bateria estiver fraca", zh: "电池电量不足时提醒", es: "Avisar cuando la batería esté baja", tw: "電池電量不足時提醒", uk: "Попереджати про низький заряд батареї"),
            t!("При 15% и 10%, без Проводника", "At 15% and 10%, when Explorer isn't running", zh: "在 15% 和 10% 时提醒（无资源管理器时）", tw: "於 15% 和 10% 時提醒（無檔案總管時）", es: "Al 15% y 10%, sin el Explorador", ja: "15%と10%で通知（エクスプローラー非実行時）", pt: "Em 15% e 10%, sem o Explorer", uk: "При 15% і 10%, без Провідника")));
    }
    v
}

fn shot_rows() -> Vec<Row> {
    let mut v = vec![
        head(t!("Захват и горячие клавиши", "Capture", zh: "截图与捕获", tw: "擷取", es: "Captura", ja: "キャプチャ", pt: "Captura", uk: "Захоплення")),
        sw_h::<44>(t!("Перехватывать снимки экрана", "Intercept screenshots", ja: "スクリーンショットを横取り", pt: "Interceptar capturas de tela", zh: "接管截图", es: "Interceptar capturas de pantalla", tw: "接管截圖", uk: "Перехоплювати знімки екрана"),
            t!("Включает встроенный инструмент снимков WinRust", "Uses WinRust's built-in snip overlay", zh: "使用 WinRust 内置截图覆盖层", tw: "使用 WinRust 內建截圖介面", es: "Usa la herramienta de captura de WinRust", ja: "WinRust 内蔵のキャプチャを使用", pt: "Usa a sobreposição de captura do WinRust", uk: "Вмикає вбудований інструмент знімків WinRust")),
        sw_h::<45>(t!("Лупа", "Pixel magnifier", ja: "ピクセル拡大鏡", pt: "Lupa de pixels", zh: "像素放大镜", es: "Lupa de píxeles", tw: "像素放大鏡", uk: "Лупа"),
            t!("Увеличение при выборе области снимка", "Zoomed loupe while selecting a region", zh: "选区时显示放大镜", tw: "選取區域時顯示放大鏡", es: "Lupa con zoom al elegir una región", ja: "範囲選択中に拡大表示します", pt: "Lupa com zoom ao selecionar área", uk: "Збільшення під час вибору області")),
        ch_h::<20>(t!("Цвет по клавише C", "Color copied by C", ja: "C でコピーする色", pt: "Cor copiada com C", zh: "按 C 复制色值", es: "Color copiado con C", tw: "按 C 複製色彩", uk: "Колір за C"),
            t!("Формат при нажатии C внутри экрана выделения", "Format copied when pressing C inside the snip overlay", zh: "在截图选区界面按 C 复制的格式", tw: "在截圖介面按 C 複製的格式", es: "Formato al pulsar C durante el recorte", ja: "切り取り中に C を押したときの形式", pt: "Formato ao pressionar C na captura", uk: "Формат при натисканні C у виділенні")),
        ch::<21>(t!("После снимка", "After taking a screenshot", ja: "撮影後の動作", pt: "Após a captura", zh: "截图后提示", es: "Tras la captura", tw: "截圖後提示", uk: "Після знімка")),
        sw_h::<46>(t!("PrtSc и при запущенном Проводнике", "PrtSc under Explorer too", ja: "エクスプローラー起動中も PrtSc", pt: "PrtSc também com o Explorer", zh: "资源管理器运行时也接管 PrtSc", es: "PrtSc también con el Explorador activo", tw: "檔案總管執行時也接管 PrtSc", uk: "PrtSc і коли запущено Провідник"),
            t!("Перехватывает встроенный Print Screen Windows", "Overrides Windows' built-in Print Screen", zh: "覆盖 Windows 自带的 Print Screen", tw: "覆寫 Windows 內建的 Print Screen", es: "Reemplaza el Print Screen de Windows", ja: "Windows 標準の Print Screen を上書き", pt: "Substitui o Print Screen do Windows", uk: "Перехоплює вбудований Print Screen Windows")),
        sw_h::<47>(t!("PrtSc выбирает область", "PrtSc captures a region", ja: "PrtSc で範囲を切り取る", pt: "PrtSc captura uma região", zh: "PrtSc 截取所选区域", es: "PrtSc captura una región", tw: "按 PrtSc 擷取選取區域", uk: "PrtSc вибирає область"),
            t!("Также действует на кнопку в Динамическом острове", "Also applies to the Dynamic Island button", zh: "同样适用于灵动岛上的按钮", tw: "同樣適用於動態島按鈕", es: "También aplica al botón de Isla dinámica", ja: "ダイナミックアイランドのボタンにも適用", pt: "Também vale para o botão da Ilha dinâmica", uk: "Також діє на кнопку Динамічного острова")),
        sw_h::<48>(t!("PrtSc открывает «Ножницы» Windows", "PrtSc opens Windows Snipping Tool", ja: "PrtSc で Snipping Tool を開く", pt: "PrtSc abre Ferramenta de Captura", zh: "PrtSc 打开 Windows 截图工具", es: "PrtSc abre Recortes de Windows", tw: "PrtSc 開啟 Windows 剪取工具", uk: "PrtSc відкриває «Ножиці» Windows"),
            t!("Также действует на кнопку в Динамическом острове", "Also applies to the Dynamic Island button", zh: "同样适用于灵动岛上的按钮", tw: "同樣適用於動態島按鈕", es: "También aplica al botón de Isla dinámica", ja: "ダイナミックアイランドのボタンにも適用", pt: "Também vale para o botão da Ilha dinâmica", uk: "Також діє на кнопку Динамічного острова")),
        head(t!("Сохранение и формат", "Save & format", zh: "保存与格式", tw: "儲存與格式", es: "Guardado y formato", ja: "保存と形式", pt: "Salvar e formato", uk: "Збереження та формат")),
        sw_h::<49>(t!("В буфер обмена", "To the clipboard", ja: "クリップボードへ", pt: "Para a área de transferência", zh: "复制到剪贴板", es: "Al portapapeles", tw: "複製到剪貼簿", uk: "До буфера обміну"),
            t!("Хотя бы один вариант сохранения остаётся включённым", "At least one destination stays enabled", zh: "至少保留一种保存方式", tw: "至少會保留一種儲存方式", es: "Al menos un destino permanece activo", ja: "少なくとも1つはオンになります", pt: "Pelo menos um destino fica ativo", uk: "Принаймні один варіант залишається ввімкненим")),
        sw_h::<50>(t!("В файл", "To a file", ja: "ファイルへ", pt: "Para um arquivo", zh: "保存为文件", es: "A un archivo", tw: "儲存為檔案", uk: "У файл"),
            t!("Хотя бы один вариант сохранения остаётся включённым", "At least one destination stays enabled", zh: "至少保留一种保存方式", tw: "至少會保留一種儲存方式", es: "Al menos un destino permanece activo", ja: "少なくとも1つはオンになります", pt: "Pelo menos um destino fica ativo", uk: "Принаймні один варіант залишається ввімкненим")),
        ch::<22>(t!("Формат файла", "File format", ja: "ファイル形式", pt: "Formato do arquivo", zh: "文件格式", es: "Formato de archivo", tw: "檔案格式", uk: "Формат файлу")),
    ];
    if read_opt("topbar-shot-format.txt") == 1 {
        v.push(ch::<23>(t!("Качество JPG", "JPG quality", ja: "JPG の品質", pt: "Qualidade do JPG", zh: "JPG 质量", es: "Calidad JPG", tw: "JPG 品質", uk: "Якість JPG")));
    }
    v.extend([
        head(t!("Запись экрана", "Recording", zh: "屏幕录制", tw: "螢幕錄影", es: "Grabación", ja: "録画", pt: "Gravação", uk: "Запис екрана")),
        sw_h::<51>(t!("Записывать звук компьютера", "Record system sound", ja: "PC の音声も録音", pt: "Gravar o som do sistema", zh: "录制电脑声音", es: "Grabar sonido del sistema", tw: "錄製電腦聲音", uk: "Записувати звук комп'ютера"),
            t!("Включает системное аудио при записи экрана", "Captures desktop audio during screen recordings", zh: "录屏时同时录制系统声音", tw: "錄影時一併錄製系統音訊", es: "Captura audio del equipo al grabar pantalla", ja: "録画中にシステム音声も収録します", pt: "Captura áudio do sistema durante gravações", uk: "Включає системне аудіо під час запису")),
        head(t!("Загрузка", "Upload", zh: "上传", tw: "上傳", es: "Subida", ja: "アップロード", pt: "Envio", uk: "Завантаження")),
        sw_h::<52>(t!("Загружать каждый снимок", "Upload every screenshot", ja: "撮影のたびにアップロード", pt: "Enviar cada captura", zh: "每次截图后上传", es: "Subir cada captura", tw: "每次截圖後上傳", uk: "Завантажувати кожен знімок"),
            &preview::upload_hint()),
        Row::Item(t!("Папка снимков…", "Screenshot folder…", ja: "保存先フォルダー…", pt: "Pasta de capturas…", zh: "截图文件夹…", es: "Carpeta de capturas…", tw: "截圖資料夾…", uk: "Тека знімків…").into(), String::new(), Cmd::BarAction(4)),
        Row::Item(t!("Шаблон имени и загрузка (topbar-shot.txt)", "Name template & upload (topbar-shot.txt)", ja: "ファイル名とアップロード (topbar-shot.txt)", pt: "Modelo e envio (topbar-shot.txt)", zh: "文件名模板与上传 (topbar-shot.txt)", es: "Plantilla y subida (topbar-shot.txt)", tw: "檔名範本與上傳 (topbar-shot.txt)", uk: "Шаблон імені та завантаження (topbar-shot.txt)").into(), String::new(), Cmd::BarAction(2)),
        Row::Item(t!("Горячие клавиши снимков…", "Screenshot hotkeys…", ja: "スクリーンショットのホットキー…", pt: "Atalhos de captura…", zh: "截图快捷键…", es: "Atajos de captura…", tw: "截圖快速鍵…", uk: "Гарячі клавіші знімків…").into(), String::new(), Cmd::OpenShortcuts(Some("topbar"))),
    ]);
    v
}

fn clock_rows() -> Vec<Row> {
    let mut v = Vec::new();
    preview_pair(&mut v, 0);
    v.extend([
        head(t!("Формат и вид", "Format & layout", zh: "格式与布局", tw: "格式與配置", es: "Formato y diseño", ja: "形式とレイアウト", pt: "Formato e layout", uk: "Формат і вигляд")),
        sw_h::<59>(t!("Показывать часы на панели", "Show clock on the taskbar", zh: "在任务栏显示时钟", tw: "在工作列顯示時鐘", es: "Mostrar el reloj en la barra", ja: "タスクバーに時計を表示", pt: "Mostrar relógio na barra", uk: "Показувати годинник на панелі"),
            t!("Календарь и уведомления всё равно доступны по Win+N", "Calendar & notifications remain available via Win+N", zh: "仍可通过 Win+N 打开日历和通知", tw: "仍可透過 Win+N 開啟行事曆與通知", es: "Calendario y notificaciones siguen disponibles con Win+N", ja: "カレンダーと通知は Win+N から開けます", pt: "Calendário e notificações seguem disponíveis via Win+N", uk: "Календар і сповіщення доступні через Win+N")),
        ch::<24>(t!("Время", "Time", tw: "時間", zh: "时间", ja: "時刻", es: "Hora", pt: "Hora", uk: "Час")),
        ch::<25>(t!("Дата", "Date", tw: "日期", zh: "日期", ja: "日付", es: "Fecha", pt: "Data", uk: "Дата")),
    ]);
    if clock_format().hour != 0 {
        v.push(sw::<53>(t!("Секунды", "Seconds", tw: "顯示秒數", zh: "显示秒数", ja: "秒を表示", es: "Segundos", pt: "Segundos", uk: "Секунди")));
    }
    v.extend([
        sw::<54>(t!("День недели", "Weekday", tw: "顯示星期", zh: "显示星期", ja: "曜日", es: "Día de la semana", pt: "Dia da semana", uk: "День тижня")),
        sw::<55>(t!("Номер недели", "Week number", tw: "顯示週數", zh: "显示周数", ja: "週番号", es: "Número de semana", pt: "Número da semana", uk: "Номер тижня")),
        sw_h::<56>(t!("Сначала дата", "Date first", tw: "日期在前", zh: "日期在前", ja: "日付を先に表示", es: "Fecha primero", pt: "Data primeiro", uk: "Спочатку дата"),
            t!("Ставит дату перед временем", "Shows the date before the time", zh: "把日期放在时间前面", tw: "將日期放在時間前面", es: "Muestra la fecha antes que la hora", ja: "時刻の前に日付を表示します", pt: "Mostra a data antes da hora", uk: "Ставить дату перед часом")),
        sw_h::<57>(t!("В одну строку", "Single line", tw: "合併成一行", zh: "合并为一行", ja: "1 行で表示", es: "Una línea", pt: "Uma linha", uk: "Один рядок"),
            t!("Время и дата рядом вместо двух строк", "Time and date side by side instead of stacked", zh: "时间与日期并排显示而非两行", tw: "時間與日期並排顯示而非兩列", es: "Hora y fecha juntas en una sola línea", ja: "2行ではなく横に並べて表示", pt: "Hora e data lado a lado em vez de empilhadas", uk: "Час і дата поруч замість двох рядків")),
    ]);
    v
}

fn more_rows() -> Vec<Row> {
    let mut v = vec![
        head(t!("Внешний вид", "Appearance", ja: "外観", pt: "Aparência", zh: "外观", es: "Apariencia", tw: "外觀", uk: "Вигляд")),
        Row::Hint(Box::new(Row::Item(t!("Тема и цвета", "Theme and colors", ja: "テーマと色", pt: "Tema e cores", zh: "主题与颜色", es: "Tema y colores", tw: "佈景主題與色彩", uk: "Тема й кольори").into(),
            t!("Персонализация", "Personalization", ja: "個人用設定", pt: "Personalização", zh: "个性化", es: "Personalización", tw: "個人化", uk: "Персоналізація").into(), Cmd::OpenPage(PERSONAL_PAGE))),
            t!("Цвета, стили, значки, углы и обои", "Colors, styles, icons, corners and wallpaper", zh: "颜色、风格、图标、边角与壁纸", tw: "色彩、風格、圖示、邊角與桌布", es: "Colores, estilos, iconos, esquinas y fondo", ja: "色・スタイル・アイコン・角・壁紙", pt: "Cores, estilos, ícones, cantos e papel de parede", uk: "Кольори, стилі, значки, кути й шпалери").into()),
        head(t!("Затемнение OLED и превью", "Preview & OLED dimming", zh: "预览与 OLED 变暗", tw: "預覽與 OLED 變暗", es: "Vista previa y atenuación OLED", ja: "プレビューと OLED 減光", pt: "Prévia e escurecimento OLED", uk: "Прев’ю й затемнення OLED")),
        sw::<60>(t!("Прозрачный фон превью окон", "Transparent preview background", ja: "プレビューの背景を透過", pt: "Fundo transparente nas prévias", zh: "透明预览背景", es: "Fondo transparente en vistas previas", tw: "視窗預覽透明背景", uk: "Прозорий фон прев’ю вікон")),
        sw_h::<61>(t!("Затемнять панель при простое", "Dim the taskbar when idle", ja: "アイドル時にタスクバーを暗く", pt: "Escurecer barra quando ociosa", zh: "空闲时调暗任务栏", es: "Atenuar barra inactiva", tw: "閒置時調暗工作列", uk: "Затемнювати панель при простої"),
            t!("Снижает выгорание OLED; возвращается при наведении", "Helps prevent OLED burn-in; reveals on hover", zh: "减少 OLED 烧屏；悬停时恢复", tw: "減少 OLED 烙印；懸停時恢復", es: "Reduce quemado OLED; vuelve al pasar el ratón", ja: "OLED焼き付き軽減・ホバーで復帰", pt: "Evita burn-in OLED; volta ao passar o mouse", uk: "Зменшує вигоряння OLED; відновлюється при наведенні")),
        ch::<26>(t!("Степень затемнения", "Dim strength", ja: "減光の強さ", pt: "Intensidade", zh: "变暗强度", es: "Intensidad", tw: "變暗強度", uk: "Ступінь затемнення")),
        ch::<27>(t!("Затемнять после ухода курсора", "Dim after mouse leaves", ja: "離れてから暗くするまで", pt: "Escurecer após o mouse sair", zh: "鼠标离开后变暗", es: "Atenuar al salir el ratón", tw: "滑鼠離開後延遲變暗", uk: "Затемнювати після курсора")),
        head(t!("Сохранённые виды", "Saved looks", ja: "保存した外観", pt: "Aparências salvas", zh: "已保存的外观", es: "Aspectos guardados", tw: "已儲存的外觀", uk: "Збережені вигляди")),
        Row::Item(t!("Сохранить текущий вид", "Save current look", ja: "現在の外観を保存", pt: "Salvar aparência atual", zh: "保存当前外观", es: "Guardar aspecto actual", tw: "儲存目前外觀", uk: "Зберегти поточний вигляд").into(), String::new(), Cmd::BarAction(5)),
    ];
    for (i, th) in winrust_common::style::themes().into_iter().take(16).enumerate() {
        v.push(Row::Item(th.name, t!("Применить", "Apply", zh: "应用", tw: "套用", es: "Aplicar", ja: "適用", pt: "Aplicar", uk: "Застосувати").into(), Cmd::BarAction(10 + i as u8)));
    }
    v.extend([
        head(t!("Меню панели и клавиши", "Bar menu & hotkeys", zh: "菜单与快捷键", tw: "選單與快速鍵", es: "Menú y atajos", ja: "メニューとキー", pt: "Menu e atalhos", uk: "Меню панелі й клавіші")),
        Row::Hint(Box::new(Row::Item(t!("Редактировать меню панели", "Edit right-click bar menu", zh: "编辑右键菜单", tw: "編輯右鍵選單", es: "Editar menú contextual", ja: "右クリックメニューを編集", pt: "Editar menu contextual", uk: "Редагувати меню панелі").into(), String::new(), Cmd::BarAction(1))),
            t!("Порядок, скрытие пунктов и разделители", "Reorder, hide items and add dividers", zh: "调整顺序、隐藏项与分隔线", tw: "調整順序、隱藏項目與分隔線", es: "Reordenar, ocultar y añadir separadores", ja: "並べ替え・非表示・区切り線", pt: "Reordenar, ocultar e adicionar divisores", uk: "Порядок, приховування пунктів і роздільники").into()),
        Row::Item(t!("Сбросить меню к порядку Windows 10", "Reset bar menu to Windows 10 order", ja: "Windows 10 の順序に戻す", pt: "Restaurar menu do Windows 10", zh: "恢复 Windows 10 菜单顺序", es: "Restablecer menú a Windows 10", tw: "重設為 Windows 10 順序", uk: "Скинути меню до Windows 10").into(), String::new(), Cmd::BarAction(0)),
        Row::Item(t!("Горячие клавиши панели и снимков…", "Taskbar & screenshot hotkeys…", ja: "バーとスクショのホットキー…", pt: "Atalhos da barra e capturas…", zh: "任务栏与截图快捷键…", es: "Atajos de barra y capturas…", tw: "工作列與截圖快速鍵…", uk: "Гарячі клавіші панелі й знімків…").into(), String::new(), Cmd::OpenShortcuts(Some("topbar"))),
        head(t!("Сброс", "Reset", ja: "リセット", pt: "Redefinir", zh: "重置", es: "Restablecer", tw: "重設", uk: "Скидання")),
        Row::Hint(Box::new(Row::Item(t!("Сбросить все настройки Topbar", "Reset all Topbar settings", ja: "Topbar 設定をすべて初期化", pt: "Redefinir todas as opções", zh: "重置全部 Topbar 设置", es: "Restablecer toda la configuración", tw: "重設全部 Topbar 設定", uk: "Скинути всі налаштування Topbar").into(), String::new(), Cmd::BarAction(6))),
            t!("Нажмите дважды, чтобы вернуть настройки по умолчанию", "Click twice to restore all defaults", zh: "点击两次以恢复所有默认设置", tw: "按兩下以還原所有預設值", es: "Haz clic dos veces para restaurar", ja: "2回クリックで既定値に戻します", pt: "Clique duas vezes para restaurar", uk: "Натисніть двічі для скидання").into()),
    ]);
    v
}
