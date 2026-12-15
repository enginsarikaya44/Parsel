//! Arayüzden bağımsız mantık: ilk kurulum, masaüstü eşitleme, kuralların uygulanması.

use crate::config::{icon_px, spacing_factor, Config, Fence, Rule};
use crate::desktop;
use crate::i18n::tr;

/// Bir hücrenin boyutu (DIP)
pub fn cell_size(cfg: &Config, f: &Fence) -> (f32, f32) {
    let px = icon_px(f.icon_size.as_deref().unwrap_or(&cfg.data.general.icon_size));
    let k = spacing_factor(&f.spacing);
    ((px + 34.0) * k, (px + 44.0) * k)
}

pub const TITLE_H: f32 = 36.0;
pub const MARGIN: f32 = 5.0;

pub fn estimate_height(cfg: &Config, f: &Fence, n_items: usize, width_dip: f32) -> f32 {
    let (cw, ch) = cell_size(cfg, f);
    let cols = (((width_dip - 2.0 * MARGIN - 12.0) / cw).floor() as usize).max(1);
    let rows = n_items.div_ceil(cols).max(1);
    (TITLE_H + 2.0 * MARGIN + rows as f32 * ch + 12.0).min(700.0)
}

/// İlk açılış: dört bölme oluştur, masaüstünü kurallara göre dağıt. `area` = (x, y, w, h) fiziksel piksel.
pub fn first_run_setup(cfg: &mut Config, present: &[String], area: (i32, i32, i32, i32), scale: f32) {
    let (ax, ay, _aw, ah) = area;
    let names = [(tr("Masaüstü"), true), (tr("Programlar"), false), (tr("Klasörler"), false),
                 (tr("Dosyalar ve belgeler"), false)];
    let w = (270.0 * scale) as i32;
    let mut ids = vec![];
    for (n, catch) in names.iter() {
        ids.push(cfg.new_fence(n, 0, 0, w, 120, *catch));
    }
    let tab = |cfg: &Config, i: usize| cfg.fence(&ids[i]).unwrap().tabs[0].id.clone();
    let rule = |id: &str, value: &str, target: String| Rule {
        id: id.into(), enabled: true, field: "kind".into(), value: value.into(), target: Some(target),
    };
    cfg.data.rules = vec![
        rule("r-sys", "system", tab(cfg, 0)),
        rule("r-prog", "program", tab(cfg, 1)),
        rule("r-dir", "folder", tab(cfg, 2)),
        rule("r-file", "file", tab(cfg, 3)),
    ];
    sync(cfg, present);
    let gap = (12.0 * scale) as i32;
    let mut y = ay + (24.0 * scale) as i32;
    let mut heights = vec![];
    for id in &ids {
        let f = cfg.fence(id).unwrap().clone();
        let n = f.tabs[0].items.len().max(1);
        let h = (estimate_height(cfg, &f, n, w as f32 / scale) * scale) as i32;
        heights.push(h);
    }
    let rolled_h = ((TITLE_H + 2.0 * MARGIN) * scale) as i32;
    let total: i32 = heights.iter().sum::<i32>() + gap * 4;
    let mut rolled = vec![false; ids.len()];
    if total > ah {
        // en uzunları topla
        let mut order: Vec<usize> = (0..ids.len()).collect();
        order.sort_by_key(|&i| -heights[i]);
        let mut t = total;
        for i in order {
            if t <= ah {
                break;
            }
            t -= heights[i] - rolled_h;
            rolled[i] = true;
        }
    }
    for (i, id) in ids.iter().enumerate() {
        let f = cfg.fence_mut(id).unwrap();
        f.x = ax + (24.0 * scale) as i32;
        f.y = y;
        f.h = heights[i];
        f.rolled = rolled[i];
        y += if rolled[i] { rolled_h } else { heights[i] } + gap;
    }
    cfg.data.first_run = false;
}

/// Masaüstündeki öğelerle yapılandırmayı eşitler. Değişiklik olduysa true.
pub fn sync(cfg: &mut Config, present: &[String]) -> bool {
    let mut changed = false;
    let assigned = cfg.assigned_items();
    let loose = cfg.data.loose.clone();
    let is_present = |p: &String| present.iter().any(|x| x == p);

    let mut removed: Vec<String> = assigned
        .iter()
        .chain(loose.iter())
        .filter(|p| !is_present(p) && !desktop::exists(p))
        .cloned()
        .collect();
    removed.dedup();
    let mut new: Vec<String> =
        present.iter().filter(|p| !assigned.contains(p) && !loose.contains(p)).cloned().collect();

    // dışarıdan yeniden adlandırma: aynı klasörde bir kayıp + bir yeni -> yerinde değiştir
    if removed.len() == 1 && new.len() == 1 && assigned.contains(&removed[0]) && desktop::same_dir(&removed[0], &new[0]) {
        let (old, nw) = (removed[0].clone(), new[0].clone());
        if let Some((fi, ti)) = cfg.locate_item(&old) {
            let items = &mut cfg.data.fences[fi].tabs[ti].items;
            if let Some(i) = items.iter().position(|p| *p == old) {
                items[i] = nw;
            }
        }
        removed.clear();
        new.clear();
        changed = true;
    }
    for p in &removed {
        cfg.unassign(p);
        changed = true;
    }
    let catch = cfg.catch_all_tab();
    for p in new {
        let target = desktop::match_rules(&cfg.data.rules, &p).filter(|t| cfg.find_tab(t).is_some()).or(catch.clone());
        match target {
            Some(tid) => cfg.tab_mut(&tid).unwrap().items.push(p),
            None => cfg.data.loose.push(p),
        }
        changed = true;
    }
    changed
}

/// Bütün masaüstünü kurallara göre yeniden dağıtır. Taşınan öğe sayısını döndürür.
pub fn apply_rules_all(cfg: &mut Config, present: &[String]) -> usize {
    let mut moved = 0;
    for p in present {
        let Some(tid) = desktop::match_rules(&cfg.data.rules, p) else { continue };
        let Some((fi, ti)) = cfg.find_tab(&tid) else { continue };
        if cfg.locate_item(p) == Some((fi, ti)) {
            continue;
        }
        cfg.unassign(p);
        cfg.data.fences[fi].tabs[ti].items.push(p.clone());
        moved += 1;
    }
    if let Some(cid) = cfg.catch_all_tab() {
        let loose: Vec<String> = cfg.data.loose.iter().filter(|p| present.contains(p)).cloned().collect();
        for p in loose {
            cfg.data.loose.retain(|x| *x != p);
            cfg.tab_mut(&cid).unwrap().items.push(p);
            moved += 1;
        }
    }
    moved
}

/// Öğeleri bir sekmeye taşır (aynı sekmedeki sıralamayı korur).
pub fn move_items(cfg: &mut Config, paths: &[String], tid: &str, index: usize) {
    let Some((fi, ti)) = cfg.find_tab(tid) else { return };
    let before = cfg.data.fences[fi].tabs[ti].items.iter().take(index).filter(|p| paths.contains(p)).count();
    let mut index = index.saturating_sub(before);
    for p in paths {
        cfg.unassign(p);
    }
    let items = &mut cfg.data.fences[fi].tabs[ti].items;
    for p in paths {
        let i = index.min(items.len());
        items.insert(i, p.clone());
        index = i + 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn setup() -> (Config, Vec<String>, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("parsel-test-{}", crate::util::rand_u32()));
        let desk = dir.join("Desktop");
        fs::create_dir_all(desk.join("Projeler")).unwrap();
        for n in ["Tarayıcı.lnk", "rapor.pdf", "foto.png", "notlar.txt"] {
            fs::write(desk.join(n), "x").unwrap();
        }
        let cfg = Config::load(dir.join("config.json"));
        let present = desktop::scan_dirs(&[desk.to_string_lossy().to_string()], &["shell:::{645FF040-5081-101B-9F08-00AA002F954E}".into()]);
        (cfg, present, desk)
    }

    #[test]
    fn first_run_distributes() {
        let (mut cfg, present, _) = setup();
        first_run_setup(&mut cfg, &present, (0, 0, 1920, 1040), 1.0);
        let names: Vec<(String, usize)> =
            cfg.data.fences.iter().map(|f| (f.tabs[0].name.clone(), f.tabs[0].items.len())).collect();
        assert_eq!(names.iter().map(|x| x.1).collect::<Vec<_>>(), vec![1, 1, 1, 3]);
        assert!(cfg.catch_all_tab().is_some());
        cfg.save().unwrap();
        let again = Config::load(cfg.path.clone());
        assert_eq!(again.data.fences.len(), 4);
    }

    #[test]
    fn sync_add_remove_rename() {
        let (mut cfg, present, desk) = setup();
        first_run_setup(&mut cfg, &present, (0, 0, 1920, 1040), 1.0);
        fs::write(desk.join("yeni.pdf"), "x").unwrap();
        let p2 = desktop::scan_dirs(&[desk.to_string_lossy().to_string()], &[]);
        assert!(sync(&mut cfg, &p2));
        let newp = desk.join("yeni.pdf").to_string_lossy().to_string();
        let (fi, _) = cfg.locate_item(&newp).unwrap();
        assert_eq!(cfg.data.fences[fi].tabs[0].name, "Dosyalar ve belgeler");
        // yeniden adlandır
        fs::rename(desk.join("yeni.pdf"), desk.join("eski.pdf")).unwrap();
        let p3 = desktop::scan_dirs(&[desk.to_string_lossy().to_string()], &[]);
        sync(&mut cfg, &p3);
        let renamed = desk.join("eski.pdf").to_string_lossy().to_string();
        assert_eq!(cfg.locate_item(&renamed), Some((fi, 0)));
        assert!(cfg.locate_item(&newp).is_none());
    }

    #[test]
    fn rules_and_move() {
        let (mut cfg, present, _) = setup();
        first_run_setup(&mut cfg, &present, (0, 0, 1920, 1040), 1.0);
        let fid = cfg.new_fence("PDF", 10, 10, 200, 200, false);
        let tid = cfg.fence(&fid).unwrap().tabs[0].id.clone();
        cfg.data.rules.insert(0, Rule { field: "ext".into(), value: ".pdf".into(), target: Some(tid.clone()), ..Default::default() });
        assert_eq!(apply_rules_all(&mut cfg, &present), 1);
        assert_eq!(cfg.fence(&fid).unwrap().tabs[0].items.len(), 1);
        let all = cfg.assigned_items();
        move_items(&mut cfg, &all[..2], &tid, 0);
        assert_eq!(cfg.fence(&fid).unwrap().tabs[0].items.len(), 3);
        cfg.delete_fence(&fid);
        assert_eq!(cfg.assigned_items().len(), present.len());
    }
}
