//! Topbar page sections and dropdown choice tables (`Op::BarOpt(id)`).

use super::{ClockFormat, appdata_dir, clock_format, flag_fn, island_rest, read_opt, reload_topbar, sections_more, set_clock_format, write_opt, write_opt_in};
use crate::*;

pub(super) fn sw<const ID: u8>(label: &str) -> Row { Row::Switch(label.into(), flag_fn::<ID>, Op::BarFlag(ID)) }
pub(super) fn sw_h<const ID: u8>(label: &str, hint: &str) -> Row { Row::Hint(Box::new(sw::<ID>(label)), hint.into()) }
pub(super) fn ch<const ID: u8>(label: &str) -> Row { Row::Cycle(label.into(), super::choice_value::<ID>, Op::BarOpt(ID)) }
pub(super) fn ch_h<const ID: u8>(label: &str, hint: &str) -> Row { Row::Hint(Box::new(ch::<ID>(label)), hint.into()) }
pub(super) fn preview_pair(v: &mut Vec<Row>, kind: u8) { v.push(Row::BarPreview(kind, 0)); v.push(Row::BarPreview(kind, 1)); }

fn delay_names() -> Vec<String> {
    vec![
        t!("Обычная", "Normal", ja: "標準", pt: "Normal", zh: "正常", cs: "Normální", es: "Normal", de: "Normal", fr: "Normal", tr: "Normal", tw: "正常", ko: "보통", uk: "Звичайна").into(),
        t!("Короткая", "Short", ja: "短い", pt: "Curto", zh: "短", cs: "Krátká", es: "Corto", de: "Kurz", fr: "Court", tr: "Kısa", tw: "短", ko: "짧게", uk: "Коротка").into(),
        t!("Длинная", "Long", ja: "長い", pt: "Longo", zh: "长", cs: "Dlouhá", es: "Largo", de: "Lang", fr: "Long", tr: "Uzun", tw: "長", ko: "길게", uk: "Довга").into(),
    ]
}

fn power_orders() -> Vec<String> {
    let r = t!("Перезагрузка", "Restart", zh: "重启", tw: "重新啟動", es: "Reiniciar", ja: "再起動", pt: "Reiniciar", uk: "Перезавантаження");
    let h = t!("Гибернация", "Hibernate", zh: "休眠", tw: "休眠", es: "Hibernar", ja: "休止状態", pt: "Hibernar", uk: "Гібернація");
    let s = t!("Выключение", "Shut down", zh: "关机", tw: "關機", es: "Apagar", ja: "シャットダウン", pt: "Desligar", uk: "Вимкнення");
    [[r, h, s], [r, s, h], [h, r, s], [h, s, r], [s, h, r], [s, r, h]].iter().map(|p| p.join(" · ")).collect()
}

const APP_ICON_PX: [u32; 6] = [0, 16, 20, 24, 28, 32];
const TRAY_ICON_PX: [u32; 4] = [0, 18, 20, 22];
const HIDE_DELAYS: [u32; 4] = [500, 1000, 2000, 5000];
const TEXT_PCTS: [u32; 4] = [85, 100, 110, 125];
const ISLAND_SIZES: [u32; 5] = [1, 0, 2, 3, 4];
const SPACINGS: [u32; 5] = [1, 2, 0, 3, 4];
const JPG_QUALS: [u32; 6] = [60, 75, 85, 90, 95, 100];

pub(super) fn choices(id: u8) -> (Vec<String>, Option<usize>) {
    let idx = |arr: &[u32], val: u32| arr.iter().position(|&v| v == val);
    let sys_def = || t!("Системный", "System default", tw: "系統預設", zh: "系统默认", ja: "システム既定", es: "Predeterminado del sistema", pt: "Padrão do sistema", uk: "Системний").into();
    match id {
        0 => (vec![
            t!("Остров (парит)", "Island (floating)", ja: "アイランド (浮遊)", pt: "Ilha (flutuante)", zh: "岛（悬浮）", es: "Isla (flotante)", tw: "動態島（懸浮）", uk: "Острів (ширяє)").into(),
            t!("Вырез (у края)", "Notch (on the edge)", ja: "ノッチ (端に接する)", pt: "Entalhe (na borda)", zh: "刘海（贴边）", es: "Muesca (en el borde)", tw: "瀏海（貼齊邊緣）", uk: "Виріз (біля краю)").into(),
        ], Some(read_opt("topbar-island-notch.txt").min(1) as usize)),
        1 => (vec![
            t!("Тонкая черта", "A tiny line", tw: "細線", zh: "细线", es: "Una línea fina", uk: "Тонка риска").into(),
            t!("Ничего", "Nothing", tw: "無", zh: "不显示", es: "Nada", uk: "Нічого").into(),
            t!("Часы", "The clock", tw: "時鐘", zh: "时钟", es: "El reloj", uk: "Годинник").into(),
        ], Some(island_rest() as usize)),
        2 => (vec!["80%", "100%", "125%", "150%", "180%"].into_iter().map(Into::into).collect(), idx(&ISLAND_SIZES, read_opt("topbar-island-alert-size.txt"))),
        3 => (vec![
            t!("Обычная", "Normal", ja: "標準", pt: "Normal", zh: "正常", cs: "Normální", es: "Normal", de: "Normal", fr: "Normale", tr: "Normal", tw: "正常", ko: "보통", uk: "Звичайна").into(),
            t!("Быстрая", "Fast", ja: "速い", pt: "Rápida", zh: "快", cs: "Rychlá", es: "Rápida", de: "Schnell", fr: "Rapide", tr: "Hızlı", tw: "快", ko: "빠르게", uk: "Швидка").into(),
            t!("Медленная", "Slow", ja: "遅い", pt: "Lenta", zh: "慢", cs: "Pomalá", es: "Lenta", de: "Langsam", fr: "Lente", tr: "Yavaş", tw: "慢", ko: "느리게", uk: "Повільна").into(),
        ], Some(read_opt("topbar-island-speed.txt").min(2) as usize)),
        4 => (delay_names(), Some(read_opt("topbar-island-delay.txt").min(2) as usize)),
        5 => {
            let cur = match read_opt("topbar-hide-delay.txt") { 0 => 2000, v => v };
            (HIDE_DELAYS.iter().map(|ms| format!("{} s", *ms as f32 / 1000.0)).collect(), idx(&HIDE_DELAYS, cur))
        }
        6 => {
            let mut v = vec![t!("Как «Размер значков»", "Match Icon size", ja: "アイコンサイズに連動", pt: "Seguir ícones", zh: "跟随图标大小", es: "Igualar tamaño de iconos", tw: "跟隨圖示大小", uk: "Як «Розмір значків»").into()];
            v.extend(APP_ICON_PX[1..].iter().map(|px| format!("{px} px")));
            let cur = read_opt("topbar-navigation-icon-px.txt");
            (v, idx(&APP_ICON_PX, if APP_ICON_PX.contains(&cur) { cur } else { 0 }))
        }
        7 => (["16 px", "18 px", "20 px", "22 px"].into_iter().map(Into::into).collect(), idx(&TRAY_ICON_PX, read_opt("topbar-tray-icon-px.txt"))),
        8 => {
            let mut v = vec![t!("Авто", "Auto", ja: "自動", pt: "Auto", zh: "自动", es: "Automático", tw: "自動", uk: "Авто").into()];
            v.extend(APP_ICON_PX[1..].iter().map(|px| format!("{px} px")));
            let cur = read_opt("topbar-app-icon-px.txt");
            (v, idx(&APP_ICON_PX, if APP_ICON_PX.contains(&cur) { cur } else { 0 }))
        }
        9 => (vec![
            t!("Плотно", "Tight", ja: "狭い", pt: "Apertado", zh: "紧凑", es: "Estrecho", tw: "緊密", uk: "Щільно").into(),
            t!("Чуть плотнее", "Tighter", ja: "やや狭い", pt: "Um pouco apertado", zh: "稍紧", es: "Algo estrecho", tw: "稍緊", uk: "Щільніше").into(),
            t!("Обычно", "Normal", ja: "標準", pt: "Normal", zh: "正常", es: "Normal", tw: "正常", uk: "Звичайно").into(),
            t!("Шире", "Wide", ja: "広い", pt: "Largo", zh: "宽", es: "Amplio", tw: "寬", uk: "Ширше").into(),
            t!("Очень широко", "Very wide", ja: "とても広い", pt: "Muito largo", zh: "很宽", es: "Muy amplio", tw: "很寬", uk: "Дуже широко").into(),
        ], idx(&SPACINGS, read_opt("topbar-spacing.txt"))),
        10 => (vec![
            t!("Постоянная подсветка", "Steady", ja: "点灯", pt: "Destaque fixo", zh: "持续亮起", es: "Fijo", tw: "持續亮起", uk: "Постійне підсвічування").into(),
            t!("Мигание", "Blink", ja: "点滅", pt: "Piscar", zh: "闪烁提醒", es: "Parpadeo", tw: "閃爍提醒", uk: "Блимання").into(),
            t!("Выкл.", "Off", ja: "オフ", pt: "Desativado", zh: "完全关闭", es: "Desactivado", tw: "完全關閉", uk: "Вимк.").into(),
        ], Some(read_opt("topbar-attention.txt").min(2) as usize)),
        11 => (vec![
            t!("Полоска", "Pill", ja: "ピル", pt: "Pílula", zh: "短条", es: "Cápsula", tw: "短條", uk: "Смужка").into(),
            t!("Точка", "Dot", ja: "ドット", pt: "Ponto", zh: "圆点", es: "Punto", tw: "圓點", uk: "Крапка").into(),
            t!("Широкая", "Wide", ja: "ワイド", pt: "Larga", zh: "长条", es: "Amplio", tw: "寬條", uk: "Широка").into(),
            t!("Нет", "None", ja: "なし", pt: "Nenhuma", zh: "无", es: "No hay", tw: "無", uk: "Немає").into(),
        ], Some(read_opt("topbar-indicator-style.txt").min(3) as usize)),
        12 => {
            let cur = match read_opt("topbar-font-percent.txt") { 0 => 100, v => v };
            (TEXT_PCTS.iter().map(|v| format!("{v} %")).collect(), idx(&TEXT_PCTS, cur))
        }
        13 => (vec![
            t!("Выкл.", "Off", ja: "オフ", pt: "Desligado", zh: "关", es: "Desactivado", tw: "關閉", uk: "Вимк.").into(),
            t!("Проценты (%)", "Percent (%)", zh: "百分比 (%)", tw: "百分比 (%)", es: "Porcentaje (%)", ja: "パーセント (%)", pt: "Porcentagem (%)", uk: "Відсотки (%)").into(),
            t!("График", "Graph", ja: "グラフ", pt: "Gráfico", zh: "波形", es: "Gráfico", tw: "圖表", uk: "Графік").into(),
        ], Some(read_opt("topbar-widget-cpu.txt").min(2) as usize)),
        14 => (vec![
            t!("Выкл", "Off", zh: "关闭", es: "Desactivado", tw: "關閉", uk: "Вимк").into(),
            t!("Значки в ряд", "Horizontal icons", zh: "横排图标", es: "Iconos horizontales", tw: "橫排圖示", uk: "Значки в ряд").into(),
            t!("Список", "Vertical list", zh: "竖排列表", es: "Lista vertical", tw: "直向清單", uk: "Список").into(),
        ], Some(match read_opt("topbar-start-recent.txt") { 2 => 1, 1 => 2, _ => 0 })),
        15 => (power_orders(), Some(read_opt("topbar-power-order.txt").min(5) as usize)),
        16 => { let d = delay_names(); (vec![d[1].clone(), d[0].clone(), d[2].clone()], Some(read_opt("topbar-preview-delay.txt").min(2) as usize)) }
        17 => (vec![
            t!("Обычно (превью)", "Default (previews)", ja: "既定 (プレビュー)", pt: "Padrão (prévias)", zh: "默认（预览）", es: "Por defecto (vistas previas)", tw: "預設（預覽）", uk: "Типово (прев’ю)").into(),
            t!("Свернуть", "Minimize", ja: "最小化", pt: "Minimizar", zh: "最小化", es: "Minimizar", tw: "最小化", uk: "Згорнути").into(),
            t!("Цикл", "Cycle", ja: "切替", pt: "Alternar", zh: "切换", es: "Alternar", tw: "切換", uk: "Цикл").into(),
        ], Some(read_opt("topbar-group-click.txt").min(2) as usize)),
        18 => (vec![
            t!("Закрыть окно", "Close window", ja: "ウィンドウを閉じる", pt: "Fechar janela", zh: "关闭窗口", es: "Cerrar ventana", tw: "關閉視窗", uk: "Закрити вікно").into(),
            t!("Новое окно приложения", "Open new instance", ja: "アプリの新しいウィンドウを開く", pt: "Abrir nova instância", zh: "打开新实例", es: "Abrir nueva instancia", tw: "開啟新應用程式視窗", uk: "Нове вікно програми").into(),
            t!("Без действия", "Do nothing", zh: "无动作", tw: "不執行動作", ja: "何もしない", pt: "Não fazer nada", es: "No hacer nada", uk: "Без дії").into(),
        ], Some(read_opt("topbar-mid-click.txt").min(2) as usize)),
        19 => (vec![
            t!("Правой кнопкой", "Right button", ja: "右ボタン", pt: "Botão direito", zh: "右键", es: "Botón derecho", tw: "滑鼠右鍵", uk: "Правою кнопкою").into(),
            t!("Средней кнопкой", "Middle button", ja: "中ボタン", pt: "Botão do meio", zh: "中键", es: "Botón central", tw: "滑鼠中鍵", uk: "Середньою кнопкою").into(),
            t!("Выключено", "Off", ja: "オフ", pt: "Desligado", zh: "关", es: "Apagado", tw: "關閉", uk: "Вимкнено").into(),
        ], Some(read_opt("topbar-drag-cancel.txt").min(2) as usize)),
        20 => (["HEX (#FFFFFF)", "RGB(255, 255, 255)"].into_iter().map(Into::into).collect(), Some(read_opt("topbar-shot-color-rgb.txt").min(1) as usize)),
        21 => (vec![
            t!("Превью", "Preview", ja: "プレビュー", pt: "Prévia", zh: "预览卡片", es: "Vista previa", tw: "預覽", uk: "Перегляд").into(),
            t!("Кратко", "Brief", ja: "簡易通知", pt: "Breve", zh: "轻提示", es: "Breve", tw: "簡短提示", uk: "Коротко").into(),
            t!("Нет", "Off", ja: "オフ", pt: "Desativada", zh: "关闭", es: "Desactivada", tw: "關閉", uk: "Вимк.").into(),
        ], Some(match read_opt("topbar-shot-hint.txt") { 2 => 1, 1 => 2, _ => 0 })),
        22 => (["PNG", "JPG", "WEBP"].into_iter().map(Into::into).collect(), Some(read_opt("topbar-shot-format.txt").min(2) as usize)),
        23 => {
            let cur = match read_opt("topbar-shot-quality.txt") { 0 => 90, q => q };
            (JPG_QUALS.iter().map(|q| q.to_string()).collect(), idx(&JPG_QUALS, cur))
        }
        24 => (vec![sys_def(), "12 h".into(), "24 h".into()], Some(match clock_format().hour { 12 => 1, 24 => 2, _ => 0 })),
        25 => {
            let roc = t!("ROC (Миньго)", "ROC (Minguo)", tw: "民國", zh: "民国", ja: "民国", es: "ROC (Minguo)", pt: "ROC (Minguo)", uk: "ROC (Міньґо)").into();
            (vec![sys_def(), "Y-M-D".into(), "D/M/Y".into(), roc], Some(clock_format().date.min(3) as usize))
        }
        _ => super::editors::extra_choices(id).unwrap_or((vec![], None)),
    }
}

pub(super) fn choose(id: u8, i: usize) {
    match id {
        0 => write_opt("topbar-island-notch.txt", i.min(1) as u32, 0),
        1 => {
            if let Some(d) = appdata_dir() {
                write_opt_in(&d, "topbar-island-rest.txt", i.min(2) as u32);
                write_opt_in(&d, "topbar-island-slim.txt", 0);
                write_opt_in(&d, "topbar-island-keep-open.txt", 0);
            }
            reload_topbar(0);
        }
        2 => if let Some(&v) = ISLAND_SIZES.get(i) { write_opt("topbar-island-alert-size.txt", v, 1); },
        3 => write_opt("topbar-island-speed.txt", i.min(2) as u32, 0),
        4 => write_opt("topbar-island-delay.txt", i.min(2) as u32, 0),
        5 => if let Some(&ms) = HIDE_DELAYS.get(i) { write_opt("topbar-hide-delay.txt", if ms == 2000 { 0 } else { ms }, 0); },
        6 => if let Some(&px) = APP_ICON_PX.get(i) { write_opt("topbar-navigation-icon-px.txt", px, 0); },
        7 => if let Some(&px) = TRAY_ICON_PX.get(i) { write_opt("topbar-tray-icon-px.txt", px, 0); },
        8 => if let Some(&px) = APP_ICON_PX.get(i) { write_opt("topbar-app-icon-px.txt", px, 0); },
        9 => if let Some(&v) = SPACINGS.get(i) { write_opt("topbar-spacing.txt", v, 0); },
        10 => write_opt("topbar-attention.txt", i.min(2) as u32, 0),
        11 => write_opt("topbar-indicator-style.txt", i.min(3) as u32, 0),
        12 => if let Some(&v) = TEXT_PCTS.get(i) { write_opt("topbar-font-percent.txt", if v == 100 { 0 } else { v }, 0); },
        13 => write_opt("topbar-widget-cpu.txt", i.min(2) as u32, 0),
        14 => write_opt("topbar-start-recent.txt", [0, 2, 1].get(i).copied().unwrap_or(0), 0),
        15 => write_opt("topbar-power-order.txt", i.min(5) as u32, 0),
        16 => write_opt("topbar-preview-delay.txt", [1, 0, 2].get(i).copied().unwrap_or(0), 0),
        17 => write_opt("topbar-group-click.txt", i.min(2) as u32, 0),
        18 => write_opt("topbar-mid-click.txt", i.min(2) as u32, 0),
        19 => write_opt("topbar-drag-cancel.txt", i.min(2) as u32, 0),
        20 => write_opt("topbar-shot-color-rgb.txt", i.min(1) as u32, 0),
        21 => write_opt("topbar-shot-hint.txt", [0, 2, 1].get(i).copied().unwrap_or(0), 0),
        22 => write_opt("topbar-shot-format.txt", i.min(2) as u32, 0),
        23 => if let Some(&q) = JPG_QUALS.get(i) { write_opt("topbar-shot-quality.txt", q, 0); },
        24 => { let f = clock_format(); set_clock_format(ClockFormat { hour: [0, 12, 24].get(i).copied().unwrap_or(0), ..f }); }
        25 => { let f = clock_format(); set_clock_format(ClockFormat { date: i.min(3) as u8, ..f }); }
        _ => { super::editors::extra_choose(id, i); }
    }
}

pub(super) fn rows_for(view: super::cards::TopbarView) -> Vec<Row> {
    use super::cards::TopbarView as V;
    use winrust_common::style as st;
    match view {
        V::Home => Vec::new(),
        V::Taskbar => look::topbar_core_rows(),
        V::Island => {
            let mut v = Vec::new();
            preview_pair(&mut v, 1);
            v.extend([
                Row::Header(t!("Основные", "General", zh: "常规", tw: "一般", es: "General", ja: "一般", pt: "Geral", uk: "Основні").into()),
                sw_h::<0>(t!("Показывать вверху экрана", "Show at the top of the screen", ja: "画面上部に表示", pt: "Mostrar no topo da tela", zh: "在屏幕顶部显示", es: "Mostrar en la parte superior de la pantalla", tw: "顯示於螢幕頂端", uk: "Показувати вгорі екрана"),
                    t!("Наведите на верхний край; клик держит 10 с, ПКМ закрывает", "Hover top edge to open · click holds 10 s · right-click closes", zh: "悬停顶部边缘展开 · 单击保持 10 秒 · 右键关闭", tw: "游標移至頂端展開 · 按一下維持 10 秒 · 右鍵關閉", es: "Pasa por el borde superior · clic mantiene 10 s · clic der. cierra", ja: "上端に合わせると展開・クリックで10秒固定・右クリックで閉じる", pt: "Passe no topo · clique mantém 10 s · botão direito fecha", uk: "Наведіть на верхній край · клік тримає 10 с · ПКМ закриває")),
                ch::<0>(t!("Форма", "Shape", ja: "形", pt: "Forma", zh: "形状", es: "Forma", tw: "形狀", uk: "Форма")),
                ch_h::<1>(t!("В покое", "When idle", tw: "閒置時", zh: "空闲时", es: "En reposo", uk: "У спокої"),
                    t!("Что показывает свёрнутая капсула", "What the collapsed pill shows", zh: "收起时胶囊显示的内容", tw: "收合時膠囊顯示的內容", es: "Qué muestra la cápsula contraída", ja: "折りたたみ時に表示する内容", pt: "O que a cápsula recolhida mostra", uk: "Що показує згорнута капсула")),
                Row::Header(t!("Уведомления и показатели", "Alerts & stats", zh: "提醒与状态", tw: "提醒與狀態", es: "Avisos y estadísticas", ja: "通知と統計", pt: "Alertas e estatísticas", uk: "Сповіщення й показники").into()),
                sw_h::<1>(t!("Краткие уведомления", "Brief system alerts", zh: "短暂系统提醒", tw: "短暫系統提醒", ja: "短いシステム通知", pt: "Alertas breves do sistema", es: "Avisos breves del sistema", uk: "Короткі сповіщення системи"),
                    t!("Громкость, яркость, клавиши и музыка — работает и без капсулы", "Volume, brightness, lock keys & media — works even when pill is off", zh: "音量、亮度、锁定键与媒体 — 关闭胶囊时也可用", tw: "音量、亮度、鎖定鍵與媒體 — 關閉膠囊時也可用", es: "Volumen, brillo, teclas y música — funciona incluso sin cápsula", ja: "音量・明るさ・ロックキー・メディア（ピルがオフでも動作）", pt: "Volume, brilho, teclas e mídia — funciona mesmo com a cápsula desligada", uk: "Гучність, яскравість, клавіші й музика — працює й без капсули")),
                ch_h::<2>(t!("Размер уведомлений", "Alert size", zh: "提醒弹出大小", tw: "提醒大小", ja: "通知のサイズ", pt: "Tamanho do alerta", es: "Tamaño del aviso", uk: "Розмір сповіщень"),
                    t!("При выборе сразу показывается на экране", "Previews live on screen when changed", zh: "更改时会在屏幕上实时预览", tw: "變更時會在螢幕上即時預覽", es: "Se previsualiza en vivo al cambiar", ja: "変更すると画面上にプレビュー表示されます", pt: "Exibe prévia ao vivo ao alterar", uk: "Одразу показується на екрані під час вибору")),
                sw::<2>(t!("Показывать процессор, память и сеть", "Show CPU, memory and network", ja: "CPU・メモリ・ネットワークを表示", pt: "Mostrar CPU, memória e rede", zh: "显示 CPU、内存和网络", es: "Mostrar CPU, memoria y red", tw: "顯示 CPU、記憶體和網路", uk: "Показувати процесор, пам'ять і мережу")),
                Row::Header(t!("Поведение", "Behavior", zh: "行为", tw: "行為", es: "Comportamiento", ja: "動作", pt: "Comportamento", uk: "Поведінка").into()),
                ch::<3>(t!("Скорость анимации", "Animation speed", ja: "アニメーションの速度", pt: "Velocidade da animação", zh: "动画速度", cs: "Rychlost animace", es: "Velocidad de la animación", de: "Animationsgeschwindigkeit", fr: "Vitesse d’animation", tr: "Animasyon hızı", tw: "動畫速度", ko: "애니메이션 속도", uk: "Швидкість анімації")),
                ch::<4>(t!("Задержка при наведении", "Hover delay to open", ja: "開くまでの待ち時間", pt: "Atraso ao passar o mouse", zh: "悬停展开延迟", es: "Retraso al pasar el ratón", tw: "懸停展開延遲", uk: "Затримка під час наведення")),
                sw::<3>(t!("Показывать над полноэкранными приложениями", "Show over full-screen apps", ja: "全画面アプリの上にも表示", pt: "Mostrar sobre apps em tela cheia", zh: "在全屏应用上显示", es: "Mostrar sobre apps a pantalla completa", tw: "在全螢幕應用程式上顯示", uk: "Показувати над повноекранними програмами")),
            ]);
            v
        }
        V::Position => {
            let mut v = Vec::new();
            preview_pair(&mut v, 2);
            v.push(Row::Header(t!("Размер и отступы", "Size & spacing", zh: "大小与间距", tw: "大小與間距", es: "Tamaño y espaciado", ja: "サイズと間隔", pt: "Tamanho e espaçamento", uk: "Розмір і відступи").into()));
            if st::autohide() {
                v.push(ch::<5>(t!("Задержка автоскрытия", "Auto-hide delay", ja: "自動非表示の遅延", pt: "Atraso para ocultar", zh: "自动隐藏延迟", es: "Retraso al ocultar", tw: "自動隱藏延遲", uk: "Затримка автоприховування")));
            }
            if matches!(st::side(), st::Side::Left | st::Side::Right) {
                v.push(sw_h::<4>(t!("Заголовки окон на боковой панели", "Window titles on the side bar", ja: "サイドバーにウィンドウのタイトルを表示", pt: "Títulos das janelas na barra lateral", zh: "侧边任务栏显示窗口标题", es: "Títulos de las ventanas en la barra lateral", tw: "側邊工作列顯示視窗標題", uk: "Заголовки вікон на бічній панелі"),
                    t!("Панель становится шире, у каждого окна своя строка", "The bar gets wider, each window gets its own row", zh: "任务栏变宽，每个窗口单独占一行", tw: "工作列會變寬，每個視窗各佔一列", es: "La barra se ensancha y cada ventana tiene su fila", ja: "バーが広がりウィンドウごとに1行になります", pt: "A barra fica mais larga e cada janela tem sua linha", uk: "Панель стає ширшою, кожне вікно має свій рядок")));
            }
            v.extend([
                sw_h::<5>(t!("Сжимать панель по значкам", "Shrink bar to fit icons", ja: "内容に合わせた幅", pt: "Ajustar largura aos ícones", zh: "宽度随图标收缩", es: "Ajustar barra a los iconos", tw: "寬度隨圖示收縮", uk: "Стискати панель за значками"),
                    t!("Компактная длина вместо всей ширины экрана", "Dock-style width instead of spanning the screen", zh: "停靠栏式宽度，而非占满屏幕", tw: "Dock 式寬度，而非佔滿螢幕", es: "Ancho tipo dock en lugar de toda la pantalla", ja: "画面幅いっぱいではなくドック状の幅にします", pt: "Largura tipo dock em vez da tela inteira", uk: "Компактна довжина замість усієї ширини екрана")),
                ch::<9>(t!("Расстояние между значками", "Space between icons", ja: "アイコンの間隔", pt: "Espaço entre os ícones", zh: "图标间距", es: "Espacio entre iconos", tw: "圖示間距", uk: "Відстань між значками")),
                ch_h::<12>(t!("Размер текста панели", "Bar text size", ja: "バーの文字サイズ", pt: "Tamanho do texto da barra", zh: "任务栏文字大小", es: "Tamaño del texto de la barra", tw: "工作列文字大小", uk: "Розмір тексту панелі"),
                    t!("Часы, заголовки окон и виджеты", "Clock, window titles and widgets", zh: "时钟、窗口标题与小组件", tw: "時鐘、視窗標題與小工具", es: "Reloj, títulos y widgets", ja: "時計・ウィンドウタイトル・ウィジェット", pt: "Relógio, títulos e widgets", uk: "Годинник, заголовки вікон і віджети")),
                Row::Header(t!("Значки и индикаторы", "Icons & indicators", zh: "图标与指示器", tw: "圖示與指示器", es: "Iconos e indicadores", ja: "アイコンとインジケーター", pt: "Ícones e indicadores", uk: "Значки та індикатори").into()),
                ch_h::<6>(t!("Значки кнопок навигации", "Navigation button icons", ja: "ナビゲーションボタンのアイコン", pt: "Ícones de navegação", zh: "导航按钮图标", es: "Iconos de navegación", tw: "導覽按鈕圖示", uk: "Значки кнопок навігації"),
                    t!("Пуск, Поиск и Представление задач", "Start, Search and Task View buttons", zh: "开始、搜索与任务视图按钮", tw: "開始、搜尋與工作檢視按鈕", es: "Botones de Inicio, Buscar y Vista de tareas", ja: "スタート・検索・タスクビュー", pt: "Iniciar, Busca e Visão de Tarefas", uk: "Пуск, Пошук і Подання завдань")),
                ch::<7>(t!("Значки трея", "Tray icons", ja: "トレイ アイコン", pt: "Ícones da bandeja", zh: "托盘图标", es: "Iconos de la bandeja", tw: "系統匣圖示", uk: "Значки трея")),
                ch_h::<8>(t!("Значки программ", "App icon size", ja: "アプリのアイコン サイズ", pt: "Tamanho dos ícones", zh: "应用图标大小", es: "Tamaño de iconos", tw: "應用程式圖示大小", uk: "Розмір значків програм"),
                    t!("Переопределяет размер значков запущенных и закреплённых программ", "Overrides running and pinned app icons (Auto uses Icon size)", zh: "覆盖运行中与固定应用的图标大小（自动跟随百分比）", tw: "覆寫執行中與釘選應用程式圖示大小（自動跟隨百分比）", es: "Anula el tamaño de apps abiertas y ancladas", ja: "実行中・ピン留めアプリアイコンの大きさを上書き", pt: "Substitui o tamanho dos ícones de apps", uk: "Перевизначає розмір значків програм (Авто бере %)")),
                sw_h::<6>(t!("Коррекция контраста значков", "Icon contrast correction", ja: "アイコンのコントラスト補正", pt: "Correção de contraste dos ícones", zh: "图标对比度校正", es: "Corrección de contraste de iconos", tw: "圖示對比度校正", uk: "Корекція контрасту значків"),
                    t!("Подстраивает только одноцветные значки", "Adjusts single-color icons only", zh: "仅调整单色图标", tw: "僅調整單色圖示", es: "Solo ajusta iconos de un solo color", ja: "単色アイコンのみ調整します", pt: "Ajusta apenas ícones de uma cor", uk: "Налаштовує лише одноколірні значки")),
                ch_h::<10>(t!("Мигание значков при запросе внимания", "Flashing app alerts", ja: "注意を引くときの表示", pt: "Alertas piscantes de apps", zh: "应用提醒样式", es: "Alertas de atención", tw: "應用程式提醒樣式", uk: "Блимання значків при увазі"),
                    t!("Как подсвечивается значок, когда окно просит внимания", "How a button highlights when a window requests attention", zh: "窗口请求注意时按钮的高亮方式", tw: "視窗要求注意時按鈕的突顯方式", es: "Cómo se destaca un botón cuando una ventana pide atención", ja: "ウィンドウが注意を求めたときの強調方法", pt: "Como o botão destaca quando uma janela pede atenção", uk: "Як підсвічується кнопка, коли вікно просить уваги")),
                ch_h::<11>(t!("Метка запущенной программы", "Running app mark", ja: "実行中のアプリの印", pt: "Marca de app em execução", zh: "运行中应用的标记", es: "Marca de aplicación en ejecución", tw: "執行中應用程式的標記", uk: "Позначка запущеної програми"),
                    t!("Индикатор под открытыми приложениями", "Indicator shown under open apps", zh: "打开的应用下方显示的指示符", tw: "開啟的應用程式下方顯示的指示器", es: "Indicador debajo de las apps abiertas", ja: "起動中アプリの下に出る目印", pt: "Indicador sob os apps abertos", uk: "Індикатор під відкритими програмами")),
                sw::<7>(t!("Анимация батареи при зарядке", "Animate the battery while charging", ja: "充電中にバッテリーをアニメーション表示", pt: "Animar a bateria durante o carregamento", zh: "充电时显示电池动画", es: "Animar la batería durante la carga", tw: "充電時顯示電池動畫", uk: "Анімація батареї під час заряджання")),
            ]);
            if (!matches!(st::style(), st::Style::Dock | st::Style::Mac) && st::side() == st::Side::Bottom) || (matches!(st::style(), st::Style::Dock) && !st::autohide()) {
                v.push(Row::Header(t!("Плавающий док", "Floating dock", zh: "悬浮停靠栏", tw: "浮動 Dock", es: "Dock flotante", ja: "フローティングドック", pt: "Doca flutuante", uk: "Плавучий док").into()));
            }
            if st::autohide() && !matches!(st::style(), st::Style::Dock | st::Style::Mac) {
                v.push(sw::<64>(t!("Плавающая панель", "Floating bar", ja: "フローティングバー", pt: "Barra flutuante", zh: "悬浮任务栏", es: "Barra flotante", tw: "浮動工作列", uk: "Плавальна панель")));
            }
            if !matches!(st::style(), st::Style::Dock | st::Style::Mac) && st::side() == st::Side::Bottom {
                v.push(sw::<8>(t!("Парить над окнами во весь экран", "Float over full-screen windows", ja: "全画面ウィンドウの上に浮かせる", pt: "Flutuar sobre janelas em tela cheia", zh: "悬浮在全屏窗口上方", es: "Flotar sobre ventanas a pantalla completa", tw: "浮動於全螢幕視窗上方", uk: "Ширяти над вікнами на весь екран")));
            }
            if matches!(st::style(), st::Style::Dock) && !st::autohide() {
                v.push(sw::<9>(t!("Окна не заходят под плавающий док", "Windows stop above the floating dock", ja: "ウィンドウをフローティングドックの上までにする", pt: "As janelas param acima da doca flutuante", zh: "窗口不延伸到悬浮停靠栏下方", es: "Las ventanas terminan encima del dock flotante", tw: "視窗不延伸到浮動 Dock 下方", uk: "Вікна не заходять під плавучий док")));
            }
            v
        }
        other => sections_more::rows_for(other),
    }
}
