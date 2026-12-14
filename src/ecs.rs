// ECS minimal hand-rolled untuk entitas dinamis (monster, proyektil,
// partikel, cincin efek). Tanpa crate ECS (bevy_ecs/hecs/legion): build
// vendored/offline dan jumlah entitas game ini kecil (slime maks 3), jadi
// framework penuh tidak sebanding. Hero/pendamping tetap singleton di
// struct Game -- logikanya bespoke, ECS hanya menambah indirection.
//
// Model: Entity = id monoton (tidak pernah dipakai ulang, id basi tidak
// bisa menunjuk entitas baru). Komponen dipecah per field dan
// dikelompokkan menurut sistem yang membaca/menulisnya bersama:
//   bersama : Position (semua), Velocity (slime/proj/partikel),
//             Life countdown (proj/partikel), Tint (partikel/ring),
//             Age countup (ring; aritmetika rendernya beda dari Life)
//   monster : Health, Ai (FSM + timer), Brute, Monster, Feedback
//   proj    : Shot (dmg/magic/ally/power, dibaca bersama saat tabrakan)
// Storage kolom bertipe per komponen; urutan storage = urutan spawn dan
// despawn mempertahankan urutan, jadi urutan iterasi dan y-sort render
// identik dengan Vec lama. Query = join antar-storage berdasarkan
// Entity: join2/join3 (baca, iterator) dan join3_mut
// (callback, karena iterator &mut majemuk tidak bisa dinyatakan tanpa
// unsafe). Sistem besar (AI musuh, proyektil) mengiterasi storage
// driver lalu join komponen lain lewat get/get_mut per Entity --
// pola sparse-join yang sama, borrow per-field supaya spawn partikel
// di tengah iterasi tetap aman.
use crate::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct Entity(pub(crate) u64);

// ---- komponen (data saja, tanpa logika) ----
#[derive(Clone, Copy, Default)]
pub(crate) struct Position(pub(crate) Vec2);
#[derive(Clone, Copy, Default)]
pub(crate) struct Velocity(pub(crate) Vec2);
#[derive(Clone, Copy, Default)]
pub(crate) struct Life(pub(crate) f32); // sisa umur, hitung mundur
#[derive(Clone, Copy, Default)]
pub(crate) struct Age(pub(crate) f32); // umur cincin, hitung naik
#[derive(Clone, Copy, Default)]
pub(crate) struct Tint(pub(crate) Color);
#[derive(Clone, Copy, Default)]
pub(crate) struct Health { pub(crate) hp: i32, pub(crate) max_hp: i32 }
// FSM musuh + timernya: dibaca/ditulis bersama oleh sistem AI
#[derive(Clone, Copy)]
pub(crate) struct Ai {
    pub(crate) state: SlimeState, pub(crate) state_t: f32, pub(crate) home: Vec2,
    pub(crate) flank: f32, pub(crate) atk_cd: f32, pub(crate) lunge_target: Vec2,
    pub(crate) hop: f32,
    pub(crate) ability_t: f32, // timer kemampuan boss (Ponggo)
    pub(crate) phase: u8, // siklus kemampuan boss
}
impl Default for Ai {
    fn default() -> Ai { Ai { state: SlimeState::Wander, state_t: 0.0,
        home: Vec2::ZERO, flank: 0.0, atk_cd: 0.0,
        lunge_target: Vec2::ZERO, hop: 0.0,
        ability_t: 0.0, phase: 0 } }
}
#[derive(Clone, Copy, Default)]
pub(crate) struct Brute(pub(crate) bool); // berat: knockback/drain besar
// identitas monster grinding: jenis + level zona + elite emas
#[derive(Clone, Copy, Default)]
pub(crate) struct Monster {
    pub(crate) kind: u8, pub(crate) lvl: i32, pub(crate) elite: bool,
}
// timer umpan balik slime: kilat kena, penanda cue parry, peringatan kontak
#[derive(Clone, Copy, Default)]
pub(crate) struct Feedback {
    pub(crate) flash: f32, pub(crate) cue_done: bool,
    pub(crate) cue_mark_t: f32, pub(crate) warn_cd: f32,
    pub(crate) slow_t: f32, // sisa slow sihir (refresh, tanpa stack)
    pub(crate) burn_t: f32, // sisa burn panah api (refresh, tanpa stack)
    pub(crate) burn_acc: f32, // akumulasi menuju tick burn berikut
    pub(crate) volley_hit: u32, // volley kipas terakhir yang mengenai (anti shotgun)
}
// power: 0 biasa, 1 tembakan skill, 2 counter hasil parry (jejak + hit-stop),
// 3 ludah monster, 4 panah api (jejak api + burn), 5 panah combo tier
#[derive(Clone, Copy, Default)]
pub(crate) struct Shot {
    pub(crate) dmg: i32, pub(crate) magic: bool,
    pub(crate) ally: bool, pub(crate) power: u8,
    pub(crate) pierce: i32, // musuh tambahan ditembus; -1 = semua
    pub(crate) burn: bool, // kena = burn DoT (panah api)
    pub(crate) hit: [u64; 32], // id target sudah kena (anti dobel; 32 menutup kerumunan segaris realistis)
    pub(crate) hit_n: u8,
    pub(crate) volley: u32, // id tembakan kipas (satu target sekali per volley)
    pub(crate) tier: u8, // langkah combo+1 untuk warna jejak; 0 bukan panah combo
}

// Storage kolom satu tipe komponen: ids[i] pemilik data[i].
pub(crate) struct Storage<T> {
    ids: Vec<Entity>,
    data: Vec<T>,
}

// API storage lengkap (insert/get/remove/query) adalah permukaan ECS-nya;
// sebagian baru dipakai tes + sistem berikut, bukan dead code kecelakaan
#[allow(dead_code)]
impl<T> Storage<T> {
    pub(crate) fn new() -> Storage<T> { Storage { ids: Vec::new(), data: Vec::new() } }
    pub(crate) fn len(&self) -> usize { self.data.len() }
    pub(crate) fn contains(&self, e: Entity) -> bool { self.ids.contains(&e) }
    pub(crate) fn ids(&self) -> &[Entity] { &self.ids }
    // entitas pada indeks iterasi (urutan spawn): indeks target dari
    // fungsi murni combat.rs berarti sama seperti era Vec
    pub(crate) fn entity_at(&self, i: usize) -> Entity {
        // indeks basi -> sentinel yang tidak pernah di-spawn; semua
        // akses komponennya jatuh ke default/no-op, bukan panic
        self.ids.get(i).copied().unwrap_or(Entity(u64::MAX))
    }
    pub(crate) fn get(&self, e: Entity) -> Option<&T> {
        self.ids.iter().position(|&id| id == e).map(|i| &self.data[i])
    }
    pub(crate) fn get_mut(&mut self, e: Entity) -> Option<&mut T> {
        self.ids.iter().position(|&id| id == e).map(move |i| &mut self.data[i])
    }
    // akses aman id basi/komponen hilang: default, tidak pernah panic
    pub(crate) fn get_or_default(&self, e: Entity) -> T
    where T: Copy + Default { self.get(e).copied().unwrap_or_default() }
    // mutasi aman: komponen hilang = no-op (tidak menghidupkan entitas)
    pub(crate) fn with_mut(&mut self, e: Entity, f: impl FnOnce(&mut T)) {
        if let Some(v) = self.get_mut(e) { f(v); }
    }
    // pasang komponen ke entitas; komponen lama (kalau ada) diganti
    pub(crate) fn insert(&mut self, e: Entity, v: T) -> Option<T> {
        match self.ids.iter().position(|&id| id == e) {
            Some(i) => Some(std::mem::replace(&mut self.data[i], v)),
            None => { self.ids.push(e); self.data.push(v); None }
        }
    }
    // lepas komponen, urutan entitas lain dipertahankan (bukan swap_remove)
    pub(crate) fn remove(&mut self, e: Entity) -> Option<T> {
        let i = self.ids.iter().position(|&id| id == e)?;
        self.ids.remove(i);
        Some(self.data.remove(i))
    }
    // query: iterasi (Entity, komponen) urut spawn
    pub(crate) fn iter(&self) -> impl Iterator<Item = (Entity, &T)> {
        self.ids.iter().copied().zip(self.data.iter())
    }
    pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = (Entity, &mut T)> {
        self.ids.iter().copied().zip(self.data.iter_mut())
    }
}

// ---- query join antar-storage berdasarkan Entity ----
// Driver = storage pertama: iterasi urut spawn-nya, entitas tanpa
// komponen pasangan dilewati. Inilah subset-iteration yang dulu tidak
// bisa dilakukan struct per archetype (mis. Position+Ai untuk target
// pendamping tanpa menyentuh Health/Feedback).
pub(crate) fn join2<'a, A, B>(a: &'a Storage<A>, b: &'a Storage<B>)
    -> impl Iterator<Item = (Entity, &'a A, &'a B)> + 'a {
    a.iter().filter_map(move |(e, av)| b.get(e).map(|bv| (e, av, bv)))
}
pub(crate) fn join3<'a, A, B, C>(a: &'a Storage<A>, b: &'a Storage<B>, c: &'a Storage<C>)
    -> impl Iterator<Item = (Entity, &'a A, &'a B, &'a C)> + 'a {
    a.iter().filter_map(move |(e, av)| match (b.get(e), c.get(e)) {
        (Some(bv), Some(cv)) => Some((e, av, bv, cv)),
        _ => None,
    })
}
// Join mut sebagai callback: iterator &mut majemuk butuh unsafe,
// callback tidak. Urutan driver sama seperti join baca.
pub(crate) fn join3_mut<A, B, C>(a: &mut Storage<A>, b: &mut Storage<B>,
                                 c: &mut Storage<C>,
                                 mut f: impl FnMut(Entity, &mut A, &mut B, &mut C)) {
    for i in 0..a.ids.len() {
        let e = a.ids[i];
        if let (Some(bv), Some(cv)) = (b.get_mut(e), c.get_mut(e)) {
            f(e, &mut a.data[i], bv, cv);
        }
    }
}

// Dunia ECS: satu storage per tipe komponen.
pub(crate) struct World {
    pub(crate) next_id: u64,
    pub(crate) pos: Storage<Position>,
    pub(crate) vel: Storage<Velocity>,
    pub(crate) life: Storage<Life>,
    pub(crate) age: Storage<Age>,
    pub(crate) tint: Storage<Tint>,
    pub(crate) health: Storage<Health>,
    pub(crate) ai: Storage<Ai>,
    pub(crate) brute: Storage<Brute>,
    pub(crate) monster: Storage<Monster>,
    pub(crate) feedback: Storage<Feedback>,
    pub(crate) shot: Storage<Shot>,
}

#[allow(dead_code)]
impl World {
    pub(crate) fn new() -> World {
        World { next_id: 0, pos: Storage::new(), vel: Storage::new(),
            life: Storage::new(), age: Storage::new(), tint: Storage::new(),
            health: Storage::new(), ai: Storage::new(), brute: Storage::new(),
            monster: Storage::new(),
            feedback: Storage::new(), shot: Storage::new() }
    }
    pub(crate) fn spawn(&mut self) -> Entity {
        let e = Entity(self.next_id);
        self.next_id += 1;
        e
    }
    // bundle spawn per archetype: komponen yang sama persis seperti
    // struct lama, nilai awal sama persis
    pub(crate) fn spawn_monster(&mut self, pos: Vec2, max_hp: i32,
                                flank: f32, kind: u8, lvl: i32,
                                elite: bool) -> Entity {
        let kind = kind.min((MONSTER_COUNT - 1) as u8);
        let brute = monster_spec(kind).heavy;
        let e = self.spawn();
        self.pos.insert(e, Position(pos));
        self.vel.insert(e, Velocity(vec2(0.0, 0.0)));
        self.health.insert(e, Health { hp: max_hp, max_hp });
        self.ai.insert(e, Ai { state: SlimeState::Wander, state_t: 0.0,
            home: pos, flank, atk_cd: 0.6, lunge_target: pos, hop: 0.5,
            ability_t: 3.0, phase: 0 });
        self.brute.insert(e, Brute(brute));
        self.monster.insert(e, Monster { kind, lvl, elite });
        self.feedback.insert(e, Feedback { flash: 0.0, cue_done: false,
            cue_mark_t: 0.0, warn_cd: 0.0, slow_t: 0.0,
            burn_t: 0.0, burn_acc: 0.0, volley_hit: 0 });
        e
    }
    pub(crate) fn spawn_proj(&mut self, pos: Vec2, vel: Vec2, dmg: i32,
                             magic: bool, life: f32, ally: bool, power: u8) -> Entity {
        let e = self.spawn();
        self.pos.insert(e, Position(pos));
        self.vel.insert(e, Velocity(vel));
        self.life.insert(e, Life(life));
        self.shot.insert(e, Shot { dmg, magic, ally, power,
            pierce: 0, burn: false, hit: [0; 32], hit_n: 0, volley: 0, tier: 0 });
        e
    }
    // proyektil panah combo/api: penetrasi + burn + power jejak
    pub(crate) fn spawn_arrow(&mut self, pos: Vec2, vel: Vec2,
                              dmg: i32, life: f32, power: u8,
                              pierce: i32, burn: bool,
                              volley: u32, tier: u8) -> Entity {
        let e = self.spawn_proj(pos, vel, dmg, false, life, false, power);
        self.shot.with_mut(e, |sh| {
            sh.pierce = pierce; sh.burn = burn;
            sh.volley = volley; sh.tier = tier;
        });
        e
    }
    pub(crate) fn spawn_particle(&mut self, pos: Vec2, vel: Vec2, life: f32,
                                 color: Color) -> Entity {
        let e = self.spawn();
        self.pos.insert(e, Position(pos));
        self.vel.insert(e, Velocity(vel));
        self.life.insert(e, Life(life));
        self.tint.insert(e, Tint(color));
        e
    }
    pub(crate) fn spawn_ring(&mut self, pos: Vec2, color: Color) -> Entity {
        let e = self.spawn();
        self.pos.insert(e, Position(pos));
        self.age.insert(e, Age(0.0));
        self.tint.insert(e, Tint(color));
        e
    }
    // despawn: lepas semua komponen entitas dari semua storage
    pub(crate) fn despawn(&mut self, e: Entity) -> bool {
        let mut any = false;
        any |= self.pos.remove(e).is_some();
        any |= self.vel.remove(e).is_some();
        any |= self.life.remove(e).is_some();
        any |= self.age.remove(e).is_some();
        any |= self.tint.remove(e).is_some();
        any |= self.health.remove(e).is_some();
        any |= self.ai.remove(e).is_some();
        any |= self.brute.remove(e).is_some();
        any |= self.monster.remove(e).is_some();
        any |= self.feedback.remove(e).is_some();
        any |= self.shot.remove(e).is_some();
        any
    }
    // posisi entitas (semua entitas dinamis punya Position)
    pub(crate) fn pos_of(&self, e: Entity) -> Vec2 { self.pos.get_or_default(e).0 }
    // bersihkan semua musuh / proyektil (kalah = arena dibersihkan);
    // partikel/cincin yang sedang tampil dibiarkan habis sendiri
    pub(crate) fn clear_slimes(&mut self) {
        let ids: Vec<Entity> = self.ai.ids().to_vec();
        for e in ids { self.despawn(e); }
    }
    pub(crate) fn clear_projs(&mut self) {
        let ids: Vec<Entity> = self.shot.ids().to_vec();
        for e in ids { self.despawn(e); }
    }
}

// sistem lifetime partikel: query Position+Velocity+Life (proyektil
// punya Life tapi tanpa Tint, jadi join Tint menyaring partikel saja);
// gerak + gravitasi + habis umur = despawn semua komponennya
pub(crate) fn particle_system(world: &mut World, dt: f32) {
    let World { pos, vel, life, tint, .. } = world;
    join3_mut(pos, vel, life, |e, p, v, l| {
        if tint.contains(e) {
            p.0 += v.0 * dt;
            v.0.y += 260.0 * dt;
            l.0 -= dt;
        }
    });
    let dead: Vec<Entity> = join2(life, tint)
        .filter(|(_, l, _)| l.0 <= 0.0).map(|(e, _, _)| e).collect();
    for e in dead { world.despawn(e); }
}

// sistem lifetime cincin efek: umur pakai waktu nyata (flash tetap
// terbaca saat hit-stop), habis 0,38 dtk = despawn semua komponennya
pub(crate) fn ring_system(world: &mut World, raw_dt: f32) {
    for (_, a) in world.age.iter_mut() { a.0 += raw_dt; }
    let dead: Vec<Entity> = world.age.iter()
        .filter(|(_, a)| a.0 >= 0.38).map(|(e, _)| e).collect();
    for e in dead { world.despawn(e); }
}
