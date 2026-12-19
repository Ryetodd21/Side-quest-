// World streaming/cell 12x9 km: scheduler murni, tanpa I/O.
// Ring aktif 3x3 wajib siap, prefetch 5x5 async, di luar
// ring player langsung unload (hysteresis 30 frame) budget
// memori keras. Pipeline OSM/DEM nanti hanya mengganti
// produsen isi cell, bukan state machine ini.
use std::collections::HashMap;

pub(crate) const CELL_M: i32 = 256;
pub(crate) const CELL_ACTIVE_R: i32 = 1;
pub(crate) const CELL_PREFETCH_R: i32 = 2;
pub(crate) const CELL_RETAIN_R: i32 = 2; // unload agresif: hanya ring player
pub(crate) const CELL_MAX: usize = 25; // ring prefetch 5x5 saja
pub(crate) const CELL_BYTES: usize = 256 * 256 * 5;
pub(crate) const CELL_BUDGET_BYTES: usize = CELL_MAX * CELL_BYTES;
pub(crate) const CELL_JOBS_PER_FRAME: usize = 2;
pub(crate) const CELL_INFLIGHT_MAX: usize = 4;
const CELL_MIN_RESIDENT_FRAMES: u64 = 30;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum CellState { Queued, Loading, Ready, Prefetch }

#[derive(Clone, Copy, Debug)]
struct Cell { state: CellState, last_used: u64, ready_since: u64 }

#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct StreamStats {
    pub(crate) active: usize, pub(crate) queued: usize,
    pub(crate) loading: usize, pub(crate) ready: usize,
    pub(crate) evicted: u64, pub(crate) sync_loads: u64,
    pub(crate) preloaded: u64, pub(crate) bytes: usize,
}

pub(crate) struct CellStream {
    cells: HashMap<(i32, i32), Cell>,
    frame: u64,
    center: (i32, i32), center_set: bool,
    evicted: u64,
    sync_loads: u64,
    preloaded: u64,
}

fn in_grid(k: (i32, i32), grid: (i32, i32)) -> bool {
    (0..grid.0).contains(&k.0) && (0..grid.1).contains(&k.1)
}
fn ring(k: (i32, i32), c: (i32, i32)) -> i32 {
    (k.0 - c.0).abs().max((k.1 - c.1).abs())
}

impl CellStream {
    pub(crate) fn new() -> Self {
        Self { cells: HashMap::new(), frame: 0, center: (0, 0), center_set: false,
               evicted: 0, sync_loads: 0, preloaded: 0 }
    }
    pub(crate) fn is_ready(&self, k: (i32, i32)) -> bool {
        matches!(self.cells.get(&k).map(|c| c.state),
                 Some(CellState::Ready | CellState::Prefetch))
    }
    pub(crate) fn mark_ready(&mut self, k: (i32, i32), sync: bool) {
        let state = if ring(k, self.center) <= CELL_ACTIVE_R {
            CellState::Ready } else { CellState::Prefetch };
        let ready_since = self.cells.get(&k)
            .filter(|c| matches!(c.state,
                CellState::Ready | CellState::Prefetch))
            .map_or(self.frame, |c| c.ready_since);
        self.cells.insert(k, Cell { state,
            last_used: self.frame, ready_since });
        if sync { self.sync_loads += 1; }
    }
    pub(crate) fn forget(&mut self, k: (i32, i32)) {
        if self.cells.remove(&k).is_some() { self.evicted += 1; }
    }
    pub(crate) fn center(&self) -> Option<(i32, i32)> {
        self.center_set.then_some(self.center) }
    pub(crate) fn set_center(&mut self, c: (i32, i32)) {
        self.center = c; self.center_set = true;
    }
    pub(crate) fn note_preload(&mut self, n: usize) {
        self.preloaded += n as u64;
    }
    /// Satu tick: antrekan ring prefetch, pilih job budget
    /// frame menurut jarak+arah kamera+kecepatan, evict
    /// cell di luar ring retain sesudah masa tinggal minimum
    /// (tekanan budget boleh memaksa yang terjauh/tertua).
    /// Mengembalikan (job untuk worker, cell untuk dibuang).
    pub(crate) fn tick(&mut self, center: (i32, i32),
        grid: (i32, i32), view: (f32, f32), vel_mps: (f32, f32),
        budget: usize) -> (Vec<(i32, i32)>, Vec<(i32, i32)>) {
        self.frame += 1;
        self.center = center; self.center_set = true;
        for dy in -CELL_PREFETCH_R..=CELL_PREFETCH_R {
            for dx in -CELL_PREFETCH_R..=CELL_PREFETCH_R {
                let k = (center.0 + dx, center.1 + dy);
                if !in_grid(k, grid) { continue; }
                match self.cells.get_mut(&k) {
                    Some(c) => {
                        c.last_used = self.frame;
                        if matches!(c.state, CellState::Ready
                            | CellState::Prefetch) {
                            c.state = if ring(k, center)
                                <= CELL_ACTIVE_R {
                                CellState::Ready
                            } else { CellState::Prefetch };
                        }
                    }
                    None => { self.cells.insert(k, Cell {
                        state: CellState::Queued,
                        last_used: self.frame,
                        ready_since: self.frame }); }
                }
            }
        }
        // Evict dulu supaya budget memori tidak pernah lewat
        // saat job baru selesai. Hysteresis: load r<=2,
        // buang r>3; bolak-balik di batas sector tidak thrash.
        let mut evict: Vec<(i32, i32)> = self.cells.iter()
            .filter(|(k, c)| ring(**k, center) > CELL_RETAIN_R
                && (self.frame - c.ready_since
                        >= CELL_MIN_RESIDENT_FRAMES
                    || self.cells.len() > CELL_MAX))
            .map(|(k, _)| *k).collect();
        // Tekanan budget: buang terjauh lalu tertua, tetapi
        // jangan pernah ring aktif/prefetch yang sedang dipakai.
        if self.cells.len() - evict.len() > CELL_MAX {
            let mut rest: Vec<((i32, i32), u64)> = self.cells
                .iter().filter(|(k, _)| !evict.contains(k)
                    && ring(**k, center) > CELL_PREFETCH_R)
                .map(|(k, c)| (*k, c.last_used)).collect();
            rest.sort_by_key(|&(k, used)| {
                (std::cmp::Reverse(ring(k, center)), used) });
            for (k, _) in rest {
                if self.cells.len() - evict.len() <= CELL_MAX {
                    break;
                }
                evict.push(k);
            }
        }
        for k in &evict { self.cells.remove(k); }
        self.evicted += evict.len() as u64;

        let inflight = self.cells.values()
            .filter(|c| c.state == CellState::Loading).count();
        let slots = budget.min(CELL_JOBS_PER_FRAME)
            .min(CELL_INFLIGHT_MAX.saturating_sub(inflight));
        let mut queued: Vec<(i32, i32)> = self.cells.iter()
            .filter(|(_, c)| c.state == CellState::Queued)
            .map(|(k, _)| *k).collect();
        queued.sort_by(|a, b| {
            crate::chunk_priority_score(a.0 - center.0,
                a.1 - center.1, view, vel_mps, CELL_M as f32)
            .total_cmp(&crate::chunk_priority_score(
                b.0 - center.0, b.1 - center.1, view, vel_mps,
                CELL_M as f32))
            .then(a.1.cmp(&b.1)).then(a.0.cmp(&b.0))
        });
        let jobs: Vec<_> = queued.into_iter().take(slots).collect();
        for k in &jobs {
            if let Some(c) = self.cells.get_mut(k) {
                c.state = CellState::Loading;
            }
        }
        (jobs, evict)
    }
    pub(crate) fn stats(&self) -> StreamStats {
        let mut s = StreamStats { evicted: self.evicted,
            sync_loads: self.sync_loads,
            preloaded: self.preloaded, ..Default::default() };
        for (k, c) in &self.cells {
            match c.state {
                CellState::Queued => s.queued += 1,
                CellState::Loading => s.loading += 1,
                CellState::Ready | CellState::Prefetch => {
                    s.ready += 1;
                    if ring(*k, self.center) <= CELL_ACTIVE_R {
                        s.active += 1;
                    }
                }
            }
        }
        s.bytes = s.ready * CELL_BYTES;
        s
    }
}
