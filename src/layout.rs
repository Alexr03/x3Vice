//! The x3Vice menu tree.
//!
//! Upstream builds every row in `build_items_raw`, where the same option sits on several
//! pages. This module decides what the user sees: each option has one home. New pages are
//! composed from upstream rows picked by their action; upstream pages that stay are shown
//! with their repeated rows dropped. Rows keep their upstream handlers, so nothing here
//! changes what an option does.

use super::{Action, MenuItem, SubmenuId, SubmenuId as S, X3ViceState};

pub(super) enum Row {
    /// Section label.
    Head(&'static str),
    /// Link to another page.
    Open(&'static str, SubmenuId),
    /// Rows of an upstream page, in the order listed. A key is an action's variant name
    /// (`ToggleSuperRun`, every row with that action), its full debug text when it has
    /// arguments (`ClonePlayerPed(1)`), or `=` and the start of a label for status rows.
    Take(SubmenuId, &'static [&'static str]),
    /// Native-only features, by their index in `hook::extras::EXTRAS`.
    Extra(&'static [u16]),
    /// A row of x3Vice's own: label, action, description, and how to read its on/off state
    /// (`None` for a plain action).
    Own(&'static str, Action, &'static str, Option<fn(&X3ViceState) -> bool>),
}
use Row::{Extra, Head, Open, Own, Take};

pub(super) struct Page {
    pub title: &'static str,
    /// Upstream page whose icon this page borrows.
    pub like: SubmenuId,
    rows: &'static [Row],
}

const fn p(n: u8) -> SubmenuId {
    SubmenuId::Page(n)
}

const PLAYER: SubmenuId = p(0);
const PL_HEALTH: SubmenuId = p(1);
const PL_WANTED: SubmenuId = p(2);
const PL_MOVE: SubmenuId = p(3);
const PL_POWERS: SubmenuId = p(4);
const PL_ACTIONS: SubmenuId = p(5);
const PL_STATS: SubmenuId = p(6);
const PL_FLAGS: SubmenuId = p(7);
const APPEARANCE: SubmenuId = p(8);
const BODY: SubmenuId = p(9);
const VEHICLE: SubmenuId = p(10);
const V_QUICK: SubmenuId = p(11);
const V_PROTECT: SubmenuId = p(12);
const V_HANDLING: SubmenuId = p(13);
const V_ABILITIES: SubmenuId = p(14);
const V_AUTOPILOT: SubmenuId = p(15);
const CUSTOMS: SubmenuId = p(16);
const C_PAINT: SubmenuId = p(17);
const C_WHEELS: SubmenuId = p(18);
const C_LIGHTS: SubmenuId = p(19);
const C_FINISH: SubmenuId = p(20);
const C_RAW: SubmenuId = p(21);
const WEAPONS: SubmenuId = p(22);
const W_GET: SubmenuId = p(23);
const W_AMMO: SubmenuId = p(24);
const W_DAMAGE: SubmenuId = p(25);
const W_AIM: SubmenuId = p(26);
const W_SPECIAL: SubmenuId = p(27);
const W_CONDITION: SubmenuId = p(28);
const WORLD: SubmenuId = p(29);
const WO_POPULATION: SubmenuId = p(30);
const WO_PHYSICS: SubmenuId = p(31);
const WO_AREA: SubmenuId = p(32);
const WO_MODES: SubmenuId = p(33);
const PEDS: SubmenuId = p(34);
const PED_SPAWN: SubmenuId = p(35);
const PED_SQUAD: SubmenuId = p(36);
const PED_WAVES: SubmenuId = p(37);
const SPOONER: SubmenuId = p(38);
const SP_PROPS: SubmenuId = p(39);
const SP_SELECTED: SubmenuId = p(40);
const SP_ATTACH: SubmenuId = p(41);
const CAMERA: SubmenuId = p(42);
const CAM_FIRST_PERSON: SubmenuId = p(43);
const CAM_FREE: SubmenuId = p(44);
const CAM_CINEMATIC: SubmenuId = p(45);
const HUD: SubmenuId = p(46);
const SYSTEM: SubmenuId = p(47);
const INPUT: SubmenuId = p(48);
const TRIPS: SubmenuId = p(49);
const STREET: SubmenuId = p(50);
const ROULETTE: SubmenuId = p(51);
const CAST: SubmenuId = p(52);
const FIT: SubmenuId = p(53);
pub(super) const PAGE_COUNT: u8 = 54;

const MAIN: Page = Page {
    title: "x3Vice",
    like: S::MainMenu,
    rows: &[
        Take(S::MainMenu, &["OpenTextPrompt(GlobalMenuSearch)"]),
        Open("Player", PLAYER),
        Open("Appearance", APPEARANCE),
        Open("Vehicle", VEHICLE),
        Open("Weapons", WEAPONS),
        Open("Teleport", S::TeleportOptions),
        Open("World", WORLD),
        Open("Peds & Squad", PEDS),
        Open("Spooner", SPOONER),
        Open("Camera & HUD", CAMERA),
        Open("System", SYSTEM),
    ],
};

pub(super) fn page(n: u8) -> Option<&'static Page> {
    const PAGES: [Page; PAGE_COUNT as usize] = [
        // 0 PLAYER
        Page { title: "Player", like: S::PlayerOptions, rows: &[
            Open("Health & Protection", PL_HEALTH),
            Open("Wanted & Heat", PL_WANTED),
            Open("Movement", PL_MOVE),
            Open("Powers", PL_POWERS),
            Open("Trips", TRIPS),
            Open("Actions & Voice", PL_ACTIONS),
            Open("Money", S::CashEditor),
            Open("Inventory", S::InventoryItems),
            Extra(&[104, 105]),
            Open("Stats & Profile", PL_STATS),
            Open("Behaviour Flags", PL_FLAGS),
        ] },
        // 1 PL_HEALTH
        Page { title: "Health & Protection", like: S::PlayerProofs, rows: &[
            Take(S::PlayerOptions, &["ReplenishPlayer", "MaxAllPlayerStats"]),
            Take(S::SurvivalCores, &["ReplenishAllCores", "CleanPedDamage"]),
            Head("Always On"),
            Take(S::PlayerOptions, &["TogglePlayerInvincible", "OpenSub(PlayerProofs)", "ToggleInfStamina"]),
            Take(S::SurvivalCores, &["ToggleInfCoresSpecial", "ToggleNeverDrown", "ToggleEagleEye", "ToggleBulletproofInVeh"]),
            Take(S::PlayerOptions, &["ToggleNoRagdoll", "ToggleNoHitReactions", "ToggleSeatbelt", "ToggleAutoClean"]),
            Extra(&[1]),
            Extra(&[27, 40]),
        ] },
        // 2 PL_WANTED
        Page { title: "Wanted & Heat", like: S::SurvivalCores, rows: &[
            Take(S::PlayerOptions, &["AdjustWantedLevel", "WipeAllCrimeHeat", "ToggleNeverWanted", "ToggleIgnored"]),
            Take(S::SurvivalCores, &["ToggleNoWitnesses", "ToggleCctvStealthShield", "ToggleNoOpenCarryPanic"]),
            Extra(&[41]),
        ] },
        // 3 PL_MOVE
        Page { title: "Movement", like: S::PlayerOptions, rows: &[
            Open("No-Clip & Free Camera", CAM_FREE),
            Take(S::PlayerOptions, &["ToggleSuperRun", "ToggleSuperJump", "ToggleSuperSwim"]),
            Extra(&[33]),
            Take(S::PlayerControls, &["ToggleAutoSprint"]),
            Take(S::PlayerOptions, &["ToggleParachuteGlide", "ToggleScubaDive", "SkyLaunchParachute", "ToggleDrunkMode"]),
            Head("Visibility & Size"),
            Take(S::PlayerOptions, &["TogglePlayerInvisible", "AdjustPlayerAlpha", "AdjustPlayerScale"]),
            Extra(&[2]),
        ] },
        // 4 PL_POWERS
        Page { title: "Powers", like: S::PlayerOptions, rows: &[
            Take(S::PlayerOptions, &[
                "OrbitalStrikeAtCrosshair", "HulkGroundSlamNow", "ToggleHulkSlamLoop", "ToggleGrapplePull",
                "ToggleBreatheFire", "ToggleGhostRider", "TogglePlayerForcefield", "ToggleHandFlamePtfx",
                "IgniteSelfOrNearby(false)", "IgniteSelfOrNearby(true)",
                "ToggleSuperPunch", "ToggleTelekinesis", "SpawnRandomPropAtCrosshair",
            ]),
        ] },
        // 5 PL_ACTIONS
        Page { title: "Actions & Voice", like: S::PlayerAnimations, rows: &[
            Take(S::PlayerAnimations, &["OpenSub(AnimationPlayer)", "CycleMovementClipSet"]),
            Head("Poses"),
            Take(S::PlayerAnimations, &["PlayerEmoteAction"]),
            Head("Voice"),
            Take(S::PlayerAnimations, &["PedVocalizeNow"]),
            Take(S::PlayerModelChanger, &["CycleVocalizeStyle", "AdjustVocalizePainType"]),
            Take(S::PlayerOptions, &["ToggleR3RandomVoice"]),
            Head("Other People"),
            Take(S::PlayerAnimations, &["RestrainNearestPed", "UnrestrainNearestPed", "ToggleCarryNearestPed"]),
            Head("Fixes"),
            Take(S::PlayerOptions, &["FixWorldPrompts"]),
            Extra(&[0]),
        ] },
        // 6 PL_STATS
        Page { title: "Stats & Profile", like: S::BodyProfiles, rows: &[
            Take(S::BodyProfiles, &["OpenSub(LiveStatsBrowser)"]),
            Head("Gym"),
            Take(S::BodyProfiles, &[
                "AdjustGymFatLevel", "AdjustStrengthLevel", "AdjustCardioLevel", "AdjustFocusLevel",
                "CycleCalorieBalance", "MaxAllGymStats", "SyncBodyNutritionNow",
            ]),
            Head("Relationship"),
            Take(S::BodyProfiles, &[
                "=Live Relationship", "AdjustRelationshipTier", "AdjustRelationshipScore",
                "ApplyRelationshipProfile", "ToggleRelationshipLock",
            ]),
            Head("Criminal Profile"),
            Take(S::BodyProfiles, &[
                "=Live Criminal Profile", "CycleTemperamentTarget", "AdjustCriminalTier", "AdjustCriminalScore",
                "ApplyCriminalProfile", "ToggleTemperamentLock", "RefreshWave6Status",
            ]),
        ] },
        // 7 PL_FLAGS
        Page { title: "Behaviour Flags", like: S::SurvivalCores, rows: &[
            Take(S::SurvivalCores, &["TogglePedConfigFlag"]),
        ] },
        // 8 APPEARANCE
        Page { title: "Appearance", like: S::WardrobeOutfits, rows: &[
            Open("Model", S::PlayerModelChanger),
            Open("Cast", CAST),
            Open("Animals", S::PlayAsAnimals),
            Extra(&[39]),
            Open("Outfits", S::WardrobeOutfits),
            Extra(&[34]),
            Open("Clothing & Hair", S::WardrobeItemsBrowser),
            Open("Hair & Fit", FIT),
            Open("Tattoos", S::TattooStudio),
            Open("Body", BODY),
        ] },
        // 9 BODY
        Page { title: "Body", like: S::PlayerBodyPhysique, rows: &[
            Take(S::PlayerBodyPhysique, &["AdjustBodyFat", "AdjustBodyMuscle", "AdjustBodyMuscleDef"]),
            Take(S::BodyProfiles, &["AdjustBodyHeightCm", "OpenSub(BodyMorphs)"]),
            Take(S::PlayerBodyPhysique, &["ToggleLockPhysique", "ResetBodyPhysique"]),
            Head("Presets"),
            Take(S::PlayerBodyPhysique, &["ApplyPhysiqueQuickPreset"]),
            Take(S::BodyProfiles, &["CycleOfficialBodyShape", "ApplyOfficialBodyShape"]),
            Extra(&[28, 139]),
        ] },
        // 10 VEHICLE
        Page { title: "Vehicle", like: S::VehicleOptions, rows: &[
            Open("Spawn", S::VehicleSpawner),
            Open("Saved Vehicles", S::SavedVehicles),
            Open("Quick Actions", V_QUICK),
            Open("Protection & Security", V_PROTECT),
            Open("Handling", V_HANDLING),
            Open("Abilities & Stunts", V_ABILITIES),
            Open("Customs", CUSTOMS),
            Open("Autopilot", V_AUTOPILOT),
        ] },
        // 11 V_QUICK
        Page { title: "Quick Actions", like: S::VehicleOptions, rows: &[
            Take(S::VehicleOptions, &["VehicleRepair"]),
            Take(S::VehicleTechSystems, &["SuperWashVehicle", "=Live Fuel Tank", "RefillVehicleFuel"]),
            Take(S::VehicleOptions, &[
                "FlipVehicleUpright", "ToggleVehEnginePower", "ToggleVehRadioMute", "OpenSub(VehicleDoors)",
                "WarpIntoLastVehicle", "StealNearestVehicle", "DeleteCurrentVehicle",
            ]),
            Extra(&[4, 6, 7, 17, 43, 166, 32]),
            Head("Cursed Rides"),
            Extra(&[160, 161, 168]),
        ] },
        // 12 V_PROTECT
        Page { title: "Protection & Security", like: S::VehicleOptions, rows: &[
            Take(S::VehicleOptions, &[
                "ToggleVehInvincible", "ToggleVehAutoRepair", "ToggleVehAutoFlip", "ToggleVehBulletproofTires",
                "ToggleVehInvisible", "ToggleVehFrozen",
            ]),
            Take(S::VehicleTechSystems, &["ToggleVehInfFuel", "AdjustVehFuelRate"]),
            Head("Locks & Keys"),
            Take(S::VehicleOptions, &[
                "ToggleVehLockState", "ToggleDisableCloneKey", "BypassCurrentOrNearestVehCloneKey",
                "GrantPedKeyCloner", "=Immobilizer",
            ]),
            Head("Trackers"),
            Take(S::VehicleOptions, &["ToggleDisableVehTracker", "DisableCurrentVehTracker", "=Vehicle Tracker"]),
            Extra(&[8, 167]),
        ] },
        // 13 V_HANDLING
        Page { title: "Handling", like: S::VehicleOptions, rows: &[
            Take(S::VehicleOptions, &[
                "AdjustVehPowerMult", "AdjustVehMaxSpeed", "AdjustVehGripMult", "ToggleVehDriftMode",
                "AdjustVehGravity", "AdjustVehSlamZ",
            ]),
            Take(S::VehicleCustoms, &["AdjustVehModKit", "AdjustVehWheelTypeId"]),
            Head("Driving Aids"),
            Take(S::VehicleTechSystems, &["ToggleVehSuperBrake", "VehicleInstantStop", "ToggleVehCarJump", "VehicleHopNow"]),
            Take(S::VehicleOptions, &["ToggleVehSlipstream"]),
            Extra(&[5, 162, 163, 164]),
        ] },
        // 14 V_ABILITIES
        Page { title: "Abilities & Stunts", like: S::VehicleOptions, rows: &[
            Take(S::VehicleOptions, &[
                "ToggleVehFly", "ToggleVehDriveOnWater", "AdjustWaterPlaneZ", "ToggleVehSuperDownforce",
                "ToggleVehHornBoost", "ToggleVehWeapons", "ToggleVehRampPlow", "ToggleVehTowMagnet",
                "ToggleVehWheelFirePtfx", "IgniteVehicleEngine",
            ]),
            Head("Stunts"),
            Take(S::VehicleOptions, &["VehicleStunt"]),
        ] },
        // 15 V_AUTOPILOT
        Page { title: "Autopilot", like: S::VehicleOptions, rows: &[
            Take(S::VehicleOptions, &[
                "AutoPilotDriveToWaypoint", "AutoPilotDriveWander", "AutoPilotStop", "AdjustAutoPilotSpeed",
                "CycleAutoPilotStyle", "ToggleAutoDrive",
            ]),
        ] },
        // 16 CUSTOMS
        Page { title: "Customs", like: S::VehicleCustoms, rows: &[
            Open("Paint", C_PAINT),
            Open("Wheels & Smoke", C_WHEELS),
            Open("Lights & Neon", C_LIGHTS),
            Open("Plate, Windows & Finish", C_FINISH),
            Open("Parts", S::VehicleLscMods),
            Open("Extras", S::VehicleExtras),
            Open("Raw Mod Slots", C_RAW),
        ] },
        // 17 C_PAINT
        Page { title: "Paint", like: S::VehicleCustoms, rows: &[
            Take(S::VehicleCustoms, &[
                "AdjustVehPaintId", "AdjustVehGloss", "AdjustVehLivery", "ToggleVehRainbow",
            ]),
            Head("Custom Colour"),
            Take(S::VehicleCustoms, &[
                "AdjustVehCustomR", "AdjustVehCustomG", "AdjustVehCustomB",
                "AdjustVehSecR", "AdjustVehSecG", "AdjustVehSecB",
            ]),
            Head("Primary Swatches"),
            Take(S::VehicleCustoms, &["ApplyVehPaintPreset"]),
            Head("Secondary Swatches"),
            Take(S::VehicleCustoms, &["ApplyVehSecPreset"]),
        ] },
        // 18 C_WHEELS
        Page { title: "Wheels & Smoke", like: S::VehicleCustoms, rows: &[
            Take(S::VehicleCustoms, &["CycleVehSmokePreset"]),
            Take(S::VehicleTechSystems, &["AdjustVehSmokeR", "AdjustVehSmokeG", "AdjustVehSmokeB"]),
        ] },
        // 19 C_LIGHTS
        Page { title: "Lights & Neon", like: S::VehicleCustoms, rows: &[
            Take(S::VehicleCustoms, &["ToggleVehHeadlightsNative", "ToggleVehHighbeamsNative"]),
            Take(S::VehicleTechSystems, &["ToggleVehAuxLights", "ToggleVehSiren", "AdjustVehLightMult", "AdjustVehLightMode"]),
            Head("Neon"),
            Take(S::VehicleCustoms, &[
                "ToggleVehNeon", "ToggleVehNeonChannel", "ToggleVehRainbowNeon",
                "AdjustVehNeonR", "AdjustVehNeonG", "AdjustVehNeonB",
            ]),
            Head("Neon Swatches"),
            Take(S::VehicleCustoms, &["ApplyVehNeonPreset"]),
        ] },
        // 20 C_FINISH
        Page { title: "Plate, Windows & Finish", like: S::VehicleCustoms, rows: &[
            Take(S::VehicleCustoms, &[
                "OpenTextPrompt(CustomPlate)", "RandomizeVehiclePlate", "AdjustVehTintParam",
                "AdjustVehDirtLevel", "AdjustVehAlpha",
            ]),
            Extra(&[165]),
        ] },
        // 21 C_RAW
        Page { title: "Raw Mod Slots", like: S::VehicleTuningIds, rows: &[
            Take(S::VehicleCustoms, &["ToggleVehModBit"]),
            Take(S::VehicleTechSystems, &["ToggleVehModBit(26)", "ToggleVehModBit(29)"]),
            Head("Bitfields"),
            Take(S::VehicleTuningIds, &[
                "AdjustVehBf1Slot", "ToggleVehBf1Selected", "AdjustVehBf2Slot", "ToggleVehBf2Selected",
            ]),
        ] },
        // 22 WEAPONS
        Page { title: "Weapons", like: S::WeaponOptions, rows: &[
            Open("Get Weapons", W_GET),
            Open("Attachments", S::WeaponAttachments),
            Open("Ammo", W_AMMO),
            Open("Damage & Fire Rate", W_DAMAGE),
            Open("Aim", W_AIM),
            Open("Special Guns", W_SPECIAL),
            Open("Condition", W_CONDITION),
        ] },
        // 23 W_GET
        Page { title: "Get Weapons", like: S::WeaponOptions, rows: &[
            Take(S::WeaponOptions, &["GiveTacticalLoadout", "RemoveAllWeapons"]),
            Head("All Weapons"),
            Take(S::WeaponOptions, &[
                "OpenTextPrompt(WeaponSearch)", "ClearWeaponSearch", "CycleWeaponCategory", "ScanLiveWeapons",
                "GiveLiveWeapon", "=No Weapons",
            ]),
            Extra(&[31, 106, 107]),
            Head("My Loadout"),
            Own("Give My Loadout", Action::LoadoutGive, "Gives you every weapon you added to My Loadout. It is kept between sessions.", None),
            Own("Add Last Weapon", Action::LoadoutAddLast, "Adds the weapon you last took from the list to My Loadout.", None),
            Own("Clear My Loadout", Action::LoadoutClear, "Empties My Loadout.", None),
        ] },
        // 24 W_AMMO
        Page { title: "Ammo", like: S::WeaponOptions, rows: &[
            Take(S::WeaponOptions, &[
                "ToggleInfAmmo", "ToggleNoReload", "ToggleFastReloadFlag", "RefillAllAmmo", "CycleWeaponAmmoType",
            ]),
        ] },
        // 25 W_DAMAGE
        Page { title: "Damage & Fire Rate", like: S::WeaponOptions, rows: &[
            Take(S::WeaponOptions, &[
                "ToggleOneHitKill", "AdjustWeaponDamage", "ToggleEngineRapidFire", "AdjustEngineRapidFireMult",
            ]),
            Head("Special Rounds"),
            Take(S::WeaponOptions, &[
                "ToggleExplosiveBullets", "ToggleFireAmmo", "ToggleTranqRounds", "ToggleExplosiveMelee",
                "CycleExplosionTag",
            ]),
        ] },
        // 26 W_AIM
        Page { title: "Aim", like: S::WeaponOptions, rows: &[
            Take(S::WeaponOptions, &["ToggleAimbot", "ToggleTriggerbot", "CycleCrosshair", "ToggleWeaponFlashlight"]),
            Extra(&[3]),
        ] },
        // 27 W_SPECIAL
        Page { title: "Special Guns", like: S::WeaponFunMods, rows: &[
            Take(S::WeaponOptions, &["CycleFunGunMode", "OpenSub(GravityGun)", "OpenSub(VehicleLaunchGun)"]),
            Head("Fire"),
            Take(S::WeaponFunMods, &["StartWorldFireCrosshair", "ExtinguishNearbyFire"]),
        ] },
        // 28 W_CONDITION
        Page { title: "Condition", like: S::WeaponOptions, rows: &[
            Take(S::WeaponOptions, &[
                "ToggleNoWepDegradation", "CleanActiveWeapon", "AdjustWeaponSoot", "AdjustWeaponDirt", "AdjustWeaponRust",
            ]),
        ] },
        // 29 WORLD
        Page { title: "World", like: S::WeatherLighting, rows: &[
            Open("Time & Speed", S::TimeOptions),
            Open("Weather & Lighting", S::WeatherLighting),
            Open("Population", WO_POPULATION),
            Open("Gravity & Water", WO_PHYSICS),
            Open("Area Actions", WO_AREA),
            Open("Rainbomizer", S::Rainbomizer),
            Open("Chaos", S::ChaosRandomizer),
            Open("Chaos Roulette", ROULETTE),
            Open("Street Events", STREET),
            Open("Modes & Missions", WO_MODES),
        ] },
        // 30 WO_POPULATION
        Page { title: "Population", like: S::PedSpawner, rows: &[
            Head("Peds"),
            Take(S::MiscOptions, &["AdjustPedDensity", "ToggleDisableAllNpcs", "TogglePedRiot", "MakeNearbyPedsSurrender"]),
            Head("Traffic"),
            Take(S::MiscOptions, &["AdjustVehDensity", "ToggleDisableAllTraffic", "ToggleMayhemTraffic"]),
            Head("Clothing"),
            Take(S::MiscOptions, &["StripNearbyNpcsClothes", "ToggleStripWorldNpcs"]),
            Extra(&[9, 12, 13, 14]),
        ] },
        // 31 WO_PHYSICS
        Page { title: "Gravity & Water", like: S::WaterSeaLevel, rows: &[
            Take(S::MiscOptions, &["AdjustWorldGravity", "ResetWorldGravity", "ToggleAntiGravTraffic", "OpenSub(WaterSeaLevel)"]),
        ] },
        // 32 WO_AREA
        Page { title: "Area Actions", like: S::MiscOptions, rows: &[
            Head("Clear"),
            Take(S::MiscOptions, &["ClearNearbyVehicles", "ClearNearbyPeds", "ClearNearbyProps", "ClearAreaAll"]),
            Head("Freeze"),
            Take(S::MiscOptions, &["FreezeNearbyVehicles", "FreezeNearbyPeds"]),
            Head("Destroy"),
            Take(S::MiscOptions, &[
                "ExplodeLookedAtVehicle", "LaunchLookedAtVehicle", "ExplodeNearbyVehicles", "LaunchNearbyVehicles",
                "LaunchNearbyPeds", "ForcePushShockwave", "ToggleBlackHole", "TriggerExplosionAhead",
            ]),
            Extra(&[10, 11]),
        ] },
        // 33 WO_MODES
        Page { title: "Modes & Missions", like: S::MissionLauncher, rows: &[
            Take(S::MiscOptions, &["OpenSub(MissionLauncher)", "OpenSub(ZombieApocalypse)", "ToggleMeteorShower", "ToggleJumpAround"]),
            Take(S::WeatherLighting, &["LaunchFireworkShow"]),
            Extra(&[42]),
            Take(S::MiscOptions, &["OpenSub(StudioPresets)"]),
        ] },
        // 34 PEDS
        Page { title: "Peds & Squad", like: S::PedSpawner, rows: &[
            Open("Spawn Ped", PED_SPAWN),
            Open("Squad", PED_SQUAD),
            Open("Wave Survival", PED_WAVES),
            Open("NPC Weapons", S::NpcWeaponAssign),
            Take(S::PedSpawner, &["ToggleRideNearestPed", "WarpToNearestTrain"]),
            Head("Nearest Ped"),
            Extra(&[18, 19, 20, 21, 22, 23]),
            Head("Nearest Ped's Clothes"),
            Extra(&[35, 36, 37, 38]),
            Head("Second Character"),
            Extra(&[25, 26, 30]),
            Head("Florida Man"),
            Extra(&[137, 138]),
        ] },
        // 35 PED_SPAWN
        Page { title: "Spawn Ped", like: S::PedSpawner, rows: &[
            Take(S::PedSpawner, &["CyclePedSpawnRole", "CyclePedWeapon", "TogglePedSpawnInvincible"]),
            Head("All Peds"),
            Take(S::PedSpawner, &[
                "OpenTextPrompt(PedSearch)", "ClearPedSearch", "CyclePedFilter", "ScanLivePeds",
                "SpawnLivePed", "=No Peds",
            ]),
            Extra(&[29]),
        ] },
        // 36 PED_SQUAD
        Page { title: "Squad", like: S::PedSpawner, rows: &[
            Take(S::PedSpawner, &[
                "=Active Defenders", "=Active Attackers", "SpawnArmedDefender", "SpawnArmedAttacker",
                "SpawnEscortConvoy", "SummonPetCompanion", "ClonePlayerPed", "ToggleBodyguardFollow",
            ]),
            Head("Orders"),
            Take(S::PedSpawner, &["CommandDefenders", "ArmAllBodyguards", "ClearBodyguards", "ClearAttackers"]),
        ] },
        // 37 PED_WAVES
        Page { title: "Wave Survival", like: S::PedSpawner, rows: &[
            Take(S::PedSpawner, &[
                "=Wave Survival", "StartWaveSurvival", "AdvanceWaveSurvival", "StopWaveSurvival", "SpawnGangWar3v3",
            ]),
        ] },
        // 38 SPOONER
        Page { title: "Spooner", like: S::ObjectSpooner, rows: &[
            Take(S::ObjectSpooner, &["ToggleSpoonerMode"]),
            Open("Spawn Props", SP_PROPS),
            Open("Selected Entity", SP_SELECTED),
            Open("Attach", SP_ATTACH),
            Take(S::ObjectSpooner, &[
                "OpenSub(SpoonerDatabase)", "OpenSub(SpoonerScenes)", "OpenSub(SpoonerMaps)", "OpenSub(SpoonerSettings)",
            ]),
            Head("Grab"),
            Take(S::ObjectSpooner, &["SpoonerGrabAimed", "SpoonerGrabNearest", "SpoonerTrackLastVehicle"]),
            Head("Teleporter Portals"),
            Take(S::ObjectSpooner, &["SpoonerDropPortal"]),
            Head("Cleanup"),
            Take(S::ObjectSpooner, &["SpoonerClearAll"]),
        ] },
        // 39 SP_PROPS
        Page { title: "Spawn Props", like: S::ObjectSpooner, rows: &[
            Take(S::ObjectSpooner, &[
                "OpenTextPrompt(PropSearch)", "ClearPropSearch", "OpenTextPrompt(SpoonerPropHash64)", "ScanLiveProps",
                "SpoonerSpawnLiveProp", "SpoonerSpawn",
            ]),
        ] },
        // 40 SP_SELECTED
        Page { title: "Selected Entity", like: S::ObjectSpooner, rows: &[
            Take(S::ObjectSpooner, &["SpoonerSelectProp"]),
            Head("Move"),
            Take(S::ObjectSpooner, &["SpoonerNudgeX", "SpoonerNudgeY", "SpoonerNudgeZ"]),
            Head("Rotate"),
            Take(S::ObjectSpooner, &["SpoonerRotateYaw", "SpoonerRotatePitch", "SpoonerRotateRoll"]),
            Head("State"),
            Take(S::ObjectSpooner, &[
                "SpoonerAdjustSelectedScale", "SpoonerAdjustSelectedAlpha", "SpoonerToggleSelectedCollision",
                "SpoonerToggleFreeze", "SpoonerToggleGod", "SpoonerCycleTaskSeq", "SpoonerCloneSelected",
                "SpoonerDeleteSelected",
            ]),
        ] },
        // 41 SP_ATTACH
        Page { title: "Attach", like: S::ObjectSpooner, rows: &[
            Take(S::ObjectSpooner, &[
                "SpoonerCycleAttachTarget", "SpoonerCycleAttachBone", "SpoonerToggleAttach",
                "SpoonerNativeAttachPlayer", "SpoonerNativeAttachVehicle", "SpoonerNativeDetach", "SpoonerDetachAll",
            ]),
            Head("Presets"),
            Take(S::ObjectSpooner, &["SpoonerQuickAttachPreset"]),
            Head("Offset"),
            Take(S::ObjectSpooner, &[
                "SpoonerAdjustAttachX", "SpoonerAdjustAttachY", "SpoonerAdjustAttachZ",
                "SpoonerAdjustAttachPitch", "SpoonerAdjustAttachRoll", "SpoonerAdjustAttachYaw",
                "SpoonerResetAttachTransform",
            ]),
        ] },
        // 42 CAMERA
        Page { title: "Camera & HUD", like: S::PlayerControls, rows: &[
            Open("First Person", CAM_FIRST_PERSON),
            Open("No-Clip & Free Camera", CAM_FREE),
            Open("Cinematic", CAM_CINEMATIC),
            Open("Vision Filters", S::VisionHax),
            Open("HUD", HUD),
        ] },
        // 43 CAM_FIRST_PERSON
        Page { title: "First Person", like: S::PlayerControls, rows: &[
            Take(S::PlayerControls, &[
                "ToggleFirstPerson", "AdjustFpFov", "CycleFpVehMode", "AdjustFpEyeZ", "AdjustFpFwdOff",
                "ToggleFpHidePed", "ResetFirstPersonSettings",
            ]),
        ] },
        // 44 CAM_FREE
        Page { title: "No-Clip & Free Camera", like: S::PlayerControls, rows: &[
            Take(S::PlayerOptions, &["ToggleFreeCam"]),
            Take(S::PlayerControls, &[
                "ToggleDetachedCam", "AdjustNoclipSpeed", "ToggleFreeCamMouseLook", "AdjustFreeCamMouseSens",
                "TeleportPlayerToPhotoCam", "ToggleFreezeWorldPhoto", "OpenSub(SettingsFreeCamBinds)",
            ]),
            Own("Ghost Observer", Action::ToggleGhostObserver, "Invisible, ignored by everyone and on the drone camera, in one switch.", Some(|s| s.ghost_observer)),
        ] },
        // 45 CAM_CINEMATIC
        Page { title: "Cinematic", like: S::PlayerControls, rows: &[
            Take(S::PlayerControls, &["AdjustCameraFov", "ResetCameraFov", "AdjustCamRollDeg", "ResetCamRollDeg"]),
            Take(S::HudOptions, &["ToggleCinematicBars"]),
            Take(S::PlayerControls, &["ToggleDisableVehCamAutoCenter"]),
            Take(S::PlayerOptions, &["ToggleDisableCinematicSlowmo"]),
            Head("Dolly Path"),
            Take(S::PlayerControls, &[
                "=Dolly Path", "DollyAddKeyframe", "ToggleDollyPlay", "AdjustDollySegSecs", "ToggleDollyLoop",
                "DollyClearKeyframes",
            ]),
            Extra(&[15]),
        ] },
        // 46 HUD
        Page { title: "HUD", like: S::HudOptions, rows: &[
            Take(S::HudOptions, &["ToggleDisplayFps", "ToggleDisplayTelemetry", "CyclePerfmonWindow"]),
            Head("Clock"),
            Take(S::HudOptions, &["ToggleDisplayClock", "ToggleAnalogueClock"]),
            Take(S::TimeOptions, &["ToggleClock24h"]),
            Head("Driving & Position"),
            Take(S::HudOptions, &["ToggleDisplaySpeedo", "ToggleSpeedoKph", "ToggleCompass", "ToggleDisplayXyzh"]),
            Head("Messages"),
            Take(S::HudOptions, &["ToggleShowNotifications", "ToggleStartupToast", "ToggleShowInstructional"]),
            Extra(&[16]),
            Own("Recording Mode", Action::ToggleCleanRecording, "Hides everything x3Vice draws, for clean footage. Press the menu key to bring it back.", None),
            Own("ESP", Action::ToggleEsp, "Marks peds and vehicles within 120 metres, with their distance.", Some(|_| crate::hook::esp::is_on())),
            Extra(&[24]),
            Own("Radar", Action::ToggleRadar, "A small top-down view of peds and vehicles within 120 metres, turning with the camera.", Some(|_| crate::hook::esp::radar_on())),
            Own("Info Panel", Action::ToggleInfoPanel, "Your health and speed, the nearest ped and vehicle, and how many are within 120 metres.", Some(|_| crate::hook::esp::info_on())),
        ] },
        // 47 SYSTEM
        Page { title: "System", like: S::Settings, rows: &[
            Open("Settings", S::Settings),
            Open("Mouse & Controller", INPUT),
            Open("Scripts", S::Scripts),
            Open("Plugins", S::Plugins),
            Open("Co-Op (experimental)", S::CoopOnline),
            Open("Tools", S::EngineTools),
            Open("Status", S::Players),
        ] },
        // 48 INPUT
        Page { title: "Mouse & Controller", like: S::Settings, rows: &[
            Take(S::PlayerControls, &[
                "ToggleMouseLookLive", "AdjustMouseSens", "AdjustMouseDeadzone", "ToggleMouseInvertY",
                "ToggleDisableRumble", "TestRumble",
            ]),
        ] },
        // 49 TRIPS
        Page { title: "Trips", like: S::VisionHax, rows: &[
            Extra(&[100, 101, 102, 103]),
        ] },
        // 50 STREET
        Page { title: "Street Events", like: S::ChaosRandomizer, rows: &[
            Extra(&[130, 131]),
            Head("From The Sky"),
            Extra(&[132, 133, 134, 135]),
            Head("Crowd"),
            Extra(&[136]),
        ] },
        // 51 ROULETTE
        Page { title: "Chaos Roulette", like: S::ChaosRandomizer, rows: &[
            Extra(&[250, 251, 252, 253]),
            Head("Running Effects"),
            Extra(&[254, 255, 256, 257]),
        ] },
        // 52 CAST
        Page { title: "Cast", like: S::PlayerModelChanger, rows: &[
            Extra(&[190, 191, 192, 193, 194]),
            Head("How"),
            Extra(&[195, 196, 197]),
        ] },
        // 53 FIT
        Page { title: "Hair & Fit", like: S::WardrobeItemsBrowser, rows: &[
            Head("Hair"),
            Extra(&[220, 221, 222]),
            Head("Fit"),
            Extra(&[224, 225, 223, 226]),
            Head("Cutscenes"),
            Extra(&[227]),
        ] },
    ];
    PAGES.get(n as usize)
}

/// Rows removed from upstream pages that stay: each lives on another page, or is a second
/// control for something that already has one. `#dup` keeps the first row and drops repeats.
fn drops(sub: SubmenuId) -> &'static [&'static str] {
    match sub {
        S::PlayerProofs => &["TogglePlayerInvincible"],
        S::PlayerModelChanger => &[
            "OpenSub(WardrobeOutfits)", "PedVocalizeNow", "ToggleR3RandomVoice", "TriggerRandomVoiceNow",
            "CycleVocalizeStyle", "AdjustVocalizePainType", "CycleMovementClipSet",
        ],
        S::PlayAsAnimals => &[
            "RestoreOriginalSkin", "TriggerTransformedMeleeAttack", "ToggleNpcAnimalAttackHotkey",
            "PedVocalizeNow", "ToggleR3RandomVoice", "TriggerRandomVoiceNow", "AdjustVocalizePainType",
        ],
        S::WardrobeOutfits => &[
            "OpenSub(PlayerModelChanger)", "OpenSub(TattooStudio)", "OpenSub(WardrobeItemsBrowser)",
            "EquipFunctionalBag", "RemoveFunctionalBag", "StripNearbyNpcsClothes", "ToggleStripWorldNpcs",
            "LoadSavedOutfit", "OpenTextPrompt(SaveOutfit)",
        ],
        S::WardrobePartTransfer => &["TakeNearestNpcOutfit"],
        S::WardrobeItemsBrowser => &["CycleEquippedOutfitTextures", "RandomizeEquippedOutfitTextures"],
        S::VehicleLscMods => &[
            "WashVehicleNative", "ToggleVehHeadlightsNative", "ToggleVehHighbeamsNative", "ApplyWindowTintPreset",
        ],
        S::VehicleExtras => &["ToggleVehNeonChannel", "ToggleVehModBit"],
        S::WeaponAttachments => &["ToggleWeaponFlashlight"],
        S::NpcWeaponAssign => &["ScanLiveWeapons"],
        S::TeleportOptions => &["TeleportNearestVehicle", "ToggleDisplayXyzh", "OpenSub(TeleportFavourites)"],
        S::WaypointManager => &[
            "TeleportWaypoint", "ToggleAutoTpWaypoint", "AutoPilotDriveToWaypoint",
            "OpenSub(WaypointFavourites)", "OpenTextPrompt(WaypointFavName)",
        ],
        S::TeleportCustomCoords => &["OpenTextPrompt(FavouriteName)"],
        S::TimeOptions => &[
            "AdjustGameSpeed", "ResetGameSpeed", "ToggleDisableCinematicSlowmo", "ToggleDisplayClock", "ToggleClock24h",
        ],
        S::WeatherLighting => &[
            "ToggleNativeNightVision", "ToggleNativeThermalVision", "LaunchFireworkShow",
            "ToggleRevealFullMap", "ResetMapFogOfWar",
        ],
        S::SpoonerDatabase => &[
            "SpoonerCloneSelected", "SpoonerToggleFreeze", "SpoonerToggleGod", "SpoonerDeleteSelected",
        ],
        S::VisionHax => &["AdjustCameraFov"],
        S::Rainbomizer => &["RandomizeFullWeatherAndWind"],
        S::RvaInspector => &["HotReloadAll"],
        S::Players => &["OpenSub(VipNightlifeHub)"],
        S::Settings => &["ResetMenuSettings#dup", "OpenSub(SettingsFreeCamBinds)"],
        S::SettingsThemes => &["ToggleModernUi"],
        _ => &[],
    }
}

/// Shorter titles for upstream pages.
pub(super) fn title(sub: SubmenuId) -> Option<&'static str> {
    if !on() {
        return None;
    }
    Some(match sub {
        S::Page(n) => page(n)?.title,
        S::CashEditor => "Money",
        S::InventoryItems => "Inventory",
        S::PlayerModelChanger => "Model",
        S::PlayAsAnimals => "Animals",
        S::WardrobeOutfits => "Outfits",
        S::WardrobeItemsBrowser => "Clothing & Hair",
        S::TattooStudio => "Tattoos",
        S::BodyMorphs => "Body Morphs",
        S::LiveStatsBrowser => "Game Stats",
        S::AnimationPlayer => "Animations",
        S::NpcWeaponAssign => "NPC Weapons",
        S::VehicleSpawner => "Spawn Vehicle",
        S::VehicleLscMods => "Parts",
        S::VehicleExtras => "Extras",
        S::VehicleDoors => "Doors",
        S::TeleportOptions => "Teleport",
        S::WaypointManager => "Waypoint",
        S::WaypointLandmarks => "Drop Waypoint At",
        S::TeleportMetro => "Landmarks",
        S::TeleportCustomCoords => "Coordinates",
        S::TeleportBookmarks => "Places",
        S::WeaponAttachments => "Attachments",
        S::WeatherLighting => "Weather & Lighting",
        S::WeatherTint => "Sky Tint",
        S::TimeOptions => "Time & Speed",
        S::SpoonerDatabase => "Entities",
        S::SpoonerScenes => "Scenes",
        S::SpoonerMaps => "Maps",
        S::Rainbomizer => "Rainbomizer",
        S::ZombieApocalypse => "Zombies",
        S::MissionLauncher => "Missions",
        S::ChaosRandomizer => "Chaos",
        S::StudioPresets => "Extras",
        S::VisionHax => "Vision Filters",
        S::HudOptions => "HUD",
        S::EngineTools => "Tools",
        S::RvaInspector => "Address Table",
        S::Players => "Status",
        S::CoopOnline => "Co-Op (experimental)",
        S::Scripts => "Scripts",
        _ => return None,
    })
}

/// Plain names for rows whose upstream label is long or says how it is implemented.
fn relabel(key: &str) -> Option<&'static str> {
    const NAMES: &[(&str, &str)] = &[
        ("OpenTextPrompt(GlobalMenuSearch)", "Search"),
        ("ReplenishPlayer", "Heal Player"),
        ("ReplenishAllCores", "Refill Cores & Special"),
        ("CleanPedDamage", "Clean Blood & Dirt"),
        ("TogglePlayerInvincible", "God Mode"),
        ("ToggleInfCoresSpecial", "Infinite Cores & Special"),
        ("ToggleNeverDrown", "Infinite Breath"),
        ("ToggleEagleEye", "Infinite Focus"),
        ("ToggleAutoClean", "Stay Clean"),
        ("ToggleSeatbelt", "Seatbelt (Never Fall Off)"),
        ("AdjustWantedLevel", "Wanted Level"),
        ("WipeAllCrimeHeat", "Clear All Heat"),
        ("ToggleNoWitnesses", "No Witnesses"),
        ("ToggleCctvStealthShield", "Hidden From CCTV"),
        ("ToggleNoOpenCarryPanic", "No Panic At Drawn Weapons"),
        ("ToggleSuperSwim", "Super Swim"),
        ("ToggleAutoSprint", "Auto Sprint"),
        ("SkyLaunchParachute", "Sky Launch With Parachute"),
        ("AdjustPlayerAlpha", "Opacity"),
        ("AdjustPlayerScale", "Size"),
        ("OrbitalStrikeAtCrosshair", "Orbital Strike"),
        ("HulkGroundSlamNow", "Ground Slam"),
        ("TogglePlayerForcefield", "Forcefield"),
        ("ToggleHandFlamePtfx", "Hand Flames"),
        ("IgniteSelfOrNearby(false)", "Ignite Self"),
        ("IgniteSelfOrNearby(true)", "Ignite Nearby Enemies"),
        ("PedVocalizeNow", "Speak Now"),
        ("ToggleR3RandomVoice", "Speak On R3"),
        ("CycleMovementClipSet", "Walk Style"),
        ("PlayerEmoteAction(5)", "Play Dead"),
        ("PlayerEmoteAction(6)", "Clear Tasks (Unstick)"),
        ("FixWorldPrompts", "Fix World Prompts"),
        ("AdjustBodyHeightCm", "Height (cm)"),
        ("VehicleRepair", "Repair & Wash"),
        ("SuperWashVehicle", "Deep Wash"),
        ("RefillVehicleFuel", "Refill Fuel"),
        ("FlipVehicleUpright", "Flip Upright"),
        ("ToggleVehEnginePower", "Engine On"),
        ("ToggleVehRadioMute", "Mute Radio"),
        ("WarpIntoLastVehicle", "Warp Into Last Spawned"),
        ("StealNearestVehicle", "Take Nearest Vehicle"),
        ("ToggleVehInvincible", "God Mode"),
        ("ToggleVehAutoRepair", "Auto Repair"),
        ("ToggleVehAutoFlip", "Auto Flip Upright"),
        ("ToggleVehInvisible", "Invisible"),
        ("ToggleVehFrozen", "Freeze In Place"),
        ("ToggleVehInfFuel", "Infinite Fuel"),
        ("ToggleVehLockState", "Lock Doors"),
        ("ToggleDisableCloneKey", "Unlock All Cars"),
        ("BypassCurrentOrNearestVehCloneKey", "Hotwire Nearest Vehicle"),
        ("GrantPedKeyCloner", "Give Key Cloner & Lockpick"),
        ("ToggleDisableVehTracker", "Auto-Remove Trackers"),
        ("DisableCurrentVehTracker", "Remove Tracker"),
        ("AdjustVehPowerMult", "Engine Power"),
        ("AdjustVehMaxSpeed", "Top Speed"),
        ("AdjustVehGripMult", "Grip"),
        ("ToggleVehDriftMode", "Drift Tyres"),
        ("AdjustVehGravity", "Gravity"),
        ("AdjustVehSlamZ", "Ride Height"),
        ("AdjustVehModKit", "Handling Style"),
        ("AdjustVehWheelTypeId", "Tyre Compound"),
        ("VehicleInstantStop", "Stop Dead"),
        ("VehicleHopNow", "Hop"),
        ("ToggleVehSlipstream", "Slipstream Boost"),
        ("ToggleVehFly", "Fly"),
        ("ToggleVehSuperDownforce", "Drive On Walls"),
        ("ToggleVehWeapons", "Vehicle Weapons"),
        ("ToggleVehRampPlow", "Ramp Plow"),
        ("ToggleVehTowMagnet", "Tow Magnet"),
        ("ToggleVehWheelFirePtfx", "Wheel Fire Trails"),
        ("IgniteVehicleEngine", "Set Engine On Fire"),
        ("AdjustVehLivery", "Livery"),
        ("AdjustVehGloss", "Gloss"),
        ("ToggleVehRainbow", "Rainbow Paint"),
        ("CycleVehSmokePreset", "Tyre Smoke"),
        ("ToggleVehNeon", "Neon"),
        ("ToggleVehRainbowNeon", "Rainbow Neon"),
        ("RandomizeVehiclePlate", "Random Plate"),
        ("AdjustVehTintParam", "Window Tint"),
        ("AdjustVehDirtLevel", "Dirt"),
        ("AdjustVehAlpha", "Opacity"),
        ("GiveTacticalLoadout", "Give Loadout"),
        ("ToggleFastReloadFlag", "Fast Reload"),
        ("CycleWeaponAmmoType", "Ammo Type"),
        ("ToggleOneHitKill", "One-Hit Kill"),
        ("ToggleEngineRapidFire", "Rapid Fire"),
        ("AdjustEngineRapidFireMult", "Rapid Fire Speed"),
        ("ToggleExplosiveBullets", "Explosive Ammo"),
        ("ToggleFireAmmo", "Fire Ammo"),
        ("ToggleExplosiveMelee", "Explosive Melee"),
        ("ToggleTranqRounds", "Tranquilizer Rounds"),
        ("CycleExplosionTag", "Explosion Type"),
        ("ToggleAimbot", "Aim Lock"),
        ("ToggleTriggerbot", "Triggerbot"),
        ("CycleCrosshair", "Crosshair"),
        ("ToggleWeaponFlashlight", "Flashlight / Laser"),
        ("CycleFunGunMode", "Fun Gun Mode"),
        ("StartWorldFireCrosshair", "Start Fire At Crosshair"),
        ("ExtinguishNearbyFire", "Put Out Nearby Fire"),
        ("AdjustPedDensity", "Ped Density"),
        ("ToggleDisableAllNpcs", "No Peds"),
        ("TogglePedRiot", "Riot"),
        ("AdjustVehDensity", "Traffic Density"),
        ("ToggleDisableAllTraffic", "No Traffic"),
        ("ToggleMayhemTraffic", "Aggressive Traffic"),
        ("StripNearbyNpcsClothes", "Strip Nearby Peds"),
        ("ToggleStripWorldNpcs", "Keep Stripping Peds"),
        ("AdjustWorldGravity", "Gravity"),
        ("ResetWorldGravity", "Reset Gravity"),
        ("ToggleAntiGravTraffic", "Floating Traffic"),
        ("ForcePushShockwave", "Shockwave"),
        ("ToggleBlackHole", "Black Hole"),
        ("TriggerExplosionAhead", "Explosion Ahead"),
        ("ToggleMeteorShower", "Meteor Shower"),
        ("ToggleJumpAround", "Jump-Around"),
        ("LaunchFireworkShow", "Firework Show"),
        ("ToggleFreeCam", "No-Clip Flight"),
        ("ToggleDetachedCam", "Drone Camera"),
        ("AdjustNoclipSpeed", "Fly Speed"),
        ("ToggleFreeCamMouseLook", "Mouse Look"),
        ("AdjustFreeCamMouseSens", "Mouse Look Sensitivity"),
        ("TeleportPlayerToPhotoCam", "Teleport Player To Camera"),
        ("ToggleFreezeWorldPhoto", "Freeze World"),
        ("AdjustCameraFov", "Field Of View"),
        ("ResetCameraFov", "Reset Field Of View"),
        ("AdjustCamRollDeg", "Roll"),
        ("ResetCamRollDeg", "Reset Roll"),
        ("ToggleCinematicBars", "Letterbox Bars"),
        ("ToggleDisableCinematicSlowmo", "No Cinematic Slow-Mo"),
        ("ToggleDisableVehCamAutoCenter", "No Vehicle Camera Re-Centre"),
        ("ToggleMouseLookLive", "Mouse Look"),
        ("SpawnGangWar3v3", "3v3 Squad Shootout"),
        ("ToggleSuperPunch", "Super Punch"),
        ("SpawnRandomPropAtCrosshair", "Drop Random Prop At Crosshair"),
        ("RefreshCashBalances", "Refresh Balances"),
        ("RefreshWave6Status", "Refresh Relationship & Profile"),
        ("ScanLivePeds", "Refresh Ped List"),
        ("ScanLiveOutfits", "Refresh Outfit List"),
        ("ScanLiveVehicles", "Refresh Vehicle List"),
        ("OpenTextPrompt(SpawnHash64)", "Enter Model Code..."),
        ("ToggleVehGhostPreview", "Preview Before Spawning"),
        ("ToggleVehSuperBrake", "Super Brake (X / LT+A)"),
        ("ScanLiveWeapons", "Refresh Weapon List"),
        ("ScanLiveAttachments", "Refresh Attachment List"),
        ("GrabLiveCoords", "Use My Position"),
        ("AdjustEngineWeatherId", "Weather Type"),
        ("ToggleEngineWeatherLock", "Lock Weather"),
        ("ScanLiveWeathers", "Refresh Weather List"),
        ("OpenTextPrompt(SpoonerPropHash64)", "Enter Prop Code..."),
        ("ScanLiveProps", "Refresh Prop List"),
        ("SpoonerNativeAttachPlayer", "Attach To Player"),
        ("SpoonerNativeAttachVehicle", "Attach To Vehicle"),
        ("SpoonerNativeDetach", "Detach Selected"),
        ("ToggleNativeNightVision", "Night Vision"),
        ("ToggleNativeThermalVision", "Thermal Vision"),
        ("ResetAllToVanilla", "Reset Everything"),
        ("ResetMenuSettings", "Reset Menu Settings"),
        ("CoopRefreshLanHosts", "Find Nearby Hosts"),
        ("HotReloadAll", "Reload Settings"),
        ("OpenSub(MemoryScanner)", "Memory Scanner"),
        ("OpenSub(RvaInspector)", "Address Table"),
        ("StopCatalogAnim(true)", "Stop Animation Now"),
        ("OpenTextPrompt(LiveStatSearch)", "Search Stats..."),
        ("ScanLiveStats", "Refresh Stats"),
        ("DumpLiveStatsTsv", "Save Stats To File"),
        ("DumpScriptStoreDiag", "Save Script Diagnostics"),
        ("OpenTextPrompt(SaveCustomTheme)", "Save Current Theme As..."),
        ("ReloadCustomSounds", "Reload Custom Sounds"),
        ("TestSound(FocusIn)", "Menu Open"),
        ("TestSound(NavUpDown)", "Scroll"),
        ("TestSound(NavLeftRight)", "Adjust"),
        ("TestSound(Select)", "Confirm"),
        ("TestSound(Back)", "Back"),
        ("TestSound(TextArrive)", "Toast"),
        ("TestSound(Error)", "Denied"),
        ("ToggleBlockAllGameInput", "Block Game Input While Menu Is Open"),
        ("ToggleSkyColor", "Custom Sky Colour"),
        ("ToggleUnlockCashCaps", "Remove Cash Limits"),
        ("ScanFirst", "First Scan"),
        ("ToggleMainHook", "Game-Thread Hook"),
    ];
    NAMES.iter().find(|(k, _)| hit(key, k)).map(|&(_, name)| name)
}

fn key(item: &MenuItem) -> String {
    format!("{:?}", item.action)
}

/// Does a row with debug key `have` match the wanted key (variant name, or full text)?
fn hit(have: &str, want: &str) -> bool {
    if want.contains(['(', '{']) {
        have == want
    } else {
        have.split(['(', '{', ' ']).next() == Some(want)
    }
}

fn wanted(item: &MenuItem, want: &str) -> bool {
    match want.strip_prefix('=') {
        Some(label) => matches!(item.action, Action::None) && item.label.starts_with(label),
        None => !item.is_break && hit(&key(item), want),
    }
}

/// Upstream labels say how a thing is built; the menu only needs to say what it does.
fn clean(label: &str) -> String {
    let mut s = label.to_owned();
    for noise in [" (LIVE)", "(LIVE)", " (Native Flag)", " (Native)", " (CWeaponInfo)", "Sandbox Engine ", "TRUE "] {
        s = s.replace(noise, "");
    }
    // Headings and status rows have no key to rename by: whole phrases, longest first.
    for (from, to) in [
        ("Active Mission Controls (Live Pause Channel)", "Active Mission"),
        ("Live Vehicle Mod Categories", "Mod Categories"),
        ("Native Engine Time Scale (Slow-Mo / Fast-Mo)", "Game Speed"),
        ("Native Plugin Host (SDK v1)", "Plugins"),
        ("Rainbomizer (Zero-RAM, Mission-Safe)", "Rainbomizer"),
        ("RAM-Safe Chaos Randomizer", "Chaos Randomizer"),
        ("Startup Preset (Auto-Restore on Boot)", "Startup Preset"),
        ("Metro Classics (Launch Game to Scan All)", "Classics"),
        ("Selected Entity Controls (3D)", "Selected Entity"),
        ("Live Mission Control (Async)", "Mission Control"),
        ("Direct Safe / Stash Shortcuts", "Safe & Stash"),
        ("Live RAM-Safety Telemetry", "Safety Status"),
        ("Live Story Mode Balances", "Balances"),
        ("Live World (rvas.json)", "World"),
        ("Direct Engine Weather", "Weather"),
        ("Remove Story Mode Cash", "Remove Cash"),
        ("Add Story Mode Cash", "Add Cash"),
        ("Story Mode Outfits", "Outfits"),
        ("Live Water Telemetry", "Water"),
        ("Live Outbreak Status", "Outbreak"),
        ("Test Frontend Cues", "Test Sounds"),
        ("Live DX12 Stats", "Performance"),
        ("Live Ring Status", "Ring"),
        ("Live Status", "Status"),
        ("Live Stats (", "Stats ("),
        ("Live Relationship", "Relationship"),
        ("Live Criminal Profile", "Criminal Profile"),
        ("Live Fuel Tank", "Fuel Tank"),
        ("Browse All Live Engine Stats", "Browse All Stats"),
        (" Live)", ")"),
    ] {
        s = s.replace(from, to);
    }
    s
}

/// Plain-word descriptions by row key, sorted by key (`src/layout_descs.in`, generated).
/// Upstream's say how a thing is built; these say what it does.
const DESCS: &[(&str, &str)] = include!("layout_descs.in");

fn redescribe(key: &str) -> Option<&'static str> {
    DESCS.binary_search_by(|(k, _)| (*k).cmp(key)).ok().map(|i| DESCS[i].1)
}

fn finish(mut item: MenuItem) -> MenuItem {
    if let Some(desc) = redescribe(&key(&item)) {
        item.description = desc.to_owned();
    }
    if let Some(name) = relabel(&key(&item)).filter(|_| !item.is_break) {
        item.label = name.to_owned();
    } else {
        item.label = clean(&item.label);
    }
    item
}

// Upstream's own tests assert its layout row by row. They keep running against the rows it
// builds, so they stay untouched and merge cleanly; the tests below turn this layout on.
#[cfg(test)]
thread_local!(static ON: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

pub(super) fn on() -> bool {
    #[cfg(test)]
    return ON.get();
    #[cfg(not(test))]
    true
}

/// Rows of `sub` as the user sees them.
pub(super) fn build(state: &X3ViceState, sub: SubmenuId) -> Vec<MenuItem> {
    if !on() {
        return state.build_items_raw(sub);
    }
    let composed = match sub {
        S::MainMenu if !state.global_search_active && state.has_trainer() => Some(&MAIN),
        S::Page(n) => page(n),
        _ => None,
    };
    let Some(pg) = composed else {
        return filtered(state, sub);
    };
    let mut cache: Vec<(SubmenuId, Vec<MenuItem>)> = Vec::new();
    let mut out = Vec::new();
    for row in pg.rows {
        match row {
            Head(label) => out.push(MenuItem::sep(&format!("---{label}---"))),
            Open(label, to) => out.push(MenuItem::submenu(label, *to, redescribe(&format!("OpenSub({to:?})")).unwrap_or(""), true)),
            Take(src, keys) => {
                if !cache.iter().any(|(s, _)| s == src) {
                    cache.push((*src, state.build_items_raw(*src)));
                }
                let rows = &cache.iter().find(|(s, _)| s == src).expect("just cached").1;
                for want in *keys {
                    out.extend(rows.iter().filter(|it| wanted(it, want)).cloned().map(finish));
                }
            }
            Own(label, action, desc, on) => out.push(match on {
                Some(on) => MenuItem::toggle(label, on(state), action.clone(), desc, true),
                None => MenuItem::option(label, action.clone(), desc, true),
            }),
            Extra(ids) => {
                use crate::hook::extras::{Kind, get, is_on, picked};
                for &id in *ids {
                    let Some(e) = get(id) else { continue };
                    out.push(match e.kind {
                        Kind::Pick(_) => {
                            let name = picked(id).map_or("", |(_, name)| name);
                            MenuItem::slider(e.label, name.to_owned(), Action::Extra(id), e.desc, true)
                        }
                        Kind::Action => MenuItem::option(e.label, Action::Extra(id), e.desc, true),
                        Kind::Slide { .. } => {
                            let v = crate::hook::extras::value(id).unwrap_or(0.0);
                            MenuItem::slider(e.label, format!("{v:.2}x"), Action::Extra(id), e.desc, true)
                        }
                        _ => MenuItem::toggle(e.label, is_on(id), Action::Extra(id), e.desc, true),
                    });
                }
            }
        }
    }
    drop_empty_sections(out)
}

fn filtered(state: &X3ViceState, sub: SubmenuId) -> Vec<MenuItem> {
    let gone = drops(sub);
    let mut seen: Vec<String> = Vec::new();
    let rows = state
        .build_items_raw(sub)
        .into_iter()
        .filter(|it| {
            gone.iter().all(|want| match want.strip_suffix("#dup") {
                Some(want) if wanted(it, want) => {
                    let k = key(it);
                    let repeat = seen.contains(&k);
                    seen.push(k);
                    !repeat
                }
                Some(_) => true,
                None => !wanted(it, want),
            })
        })
        .map(finish)
        .collect();
    drop_empty_sections(rows)
}

/// A section label with no rows under it is noise.
fn drop_empty_sections(rows: Vec<MenuItem>) -> Vec<MenuItem> {
    let mut out: Vec<MenuItem> = Vec::with_capacity(rows.len());
    for it in rows {
        if it.is_break && out.last().is_some_and(|prev| prev.is_break) {
            out.pop();
        }
        out.push(it);
    }
    if out.last().is_some_and(|it| it.is_break) {
        out.pop();
    }
    out
}

/// Every page that can be opened from the main menu, in menu order.
pub(super) fn reachable(state: &X3ViceState) -> Vec<SubmenuId> {
    let mut found = vec![S::MainMenu];
    let mut next = 0;
    while next < found.len() {
        for it in build(state, found[next]) {
            if let Action::OpenSub(to) = it.action
                && !found.contains(&to)
            {
                found.push(to);
            }
        }
        next += 1;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> X3ViceState {
        ON.set(true);
        X3ViceState::new()
    }

    /// Actions that are allowed on two pages: each list needs its own rescan row, and the
    /// squad and NPC pages both pick from the one weapon selector.
    const SHARED: &[&str] = &["ScanLivePeds", "CyclePedWeapon", "None"];

    #[test]
    fn every_option_has_one_home() {
        let s = state();
        let mut homes: Vec<(String, SubmenuId)> = Vec::new();
        let mut twice = Vec::new();
        for sub in reachable(&s) {
            let mut here: Vec<String> = Vec::new();
            for it in build(&s, sub).iter().filter(|it| !it.is_break) {
                let k = key(it);
                if k.starts_with("OpenSub") || SHARED.iter().any(|a| hit(&k, a)) || here.contains(&k) {
                    continue;
                }
                if let Some((_, other)) = homes.iter().find(|(h, _)| *h == k) {
                    twice.push(format!("{k}: {other:?} and {sub:?}"));
                }
                here.push(k);
            }
            homes.extend(here.into_iter().map(|k| (k, sub)));
        }
        assert!(twice.is_empty(), "options on two pages:\n{}", twice.join("\n"));
    }

    #[test]
    fn every_picked_row_exists_upstream() {
        let s = state();
        let mut missing = Vec::new();
        for pg in (0..PAGE_COUNT).filter_map(page).chain([&MAIN]) {
            for row in pg.rows {
                let Take(src, keys) = row else { continue };
                let rows = s.build_items_raw(*src);
                for want in *keys {
                    // list rows and status rows depend on the running game
                    let live_only = [
                        "GiveLiveWeapon", "SpawnLivePed", "SpoonerSpawnLiveProp", "ClonePlayerPed",
                        "ClearWeaponSearch", "ClearPedSearch", "ClearPropSearch",
                        "AdvanceWaveSurvival", "StopWaveSurvival",
                    ]
                        .contains(want)
                        || want.starts_with('=');
                    if !live_only && !rows.iter().any(|it| wanted(it, want)) {
                        missing.push(format!("{}: {want} not on {src:?}", pg.title));
                    }
                }
            }
        }
        assert!(missing.is_empty(), "{}", missing.join("\n"));
    }

    #[test]
    fn no_reachable_page_is_empty() {
        let s = state();
        for sub in reachable(&s) {
            assert!(!build(&s, sub).is_empty() || matches!(sub, S::PluginCustom(_)), "{sub:?} is empty");
        }
        assert!(page(PAGE_COUNT).is_none(), "PAGE_COUNT is not the number of pages");
    }

    #[test]
    fn search_finds_an_option_on_its_new_page() {
        let mut s = state();
        s.run_global_menu_search("Drift Tyres");
        let hit = s.global_search_hits.first().expect("a hit");
        assert_eq!((hit.sub, hit.label.as_str()), (V_HANDLING, "Drift Tyres"));
    }

    /// `X3VICE_SHOTS=<dir>` renders a few pages to BMP, to look at the menu without the game.
    #[test]
    fn dump_shots() {
        let Ok(dir) = std::env::var("X3VICE_SHOTS") else { return };
        let _guard = crate::TEST_INPUT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::path::PathBuf::from(dir);
        let mut s = state();
        s.is_open = true;
        s.player_invincible = true;
        s.cfg.show_description_bar = true;
        let mut r = crate::render::X3ViceRenderer::new();
        for (name, sub, op) in [
            ("main", S::MainMenu, 1),
            ("health", PL_HEALTH, 5),
            ("handling", V_HANDLING, 2),
            ("area", WO_AREA, 1),
            ("settings", S::Settings, 3),
            ("themes", S::SettingsThemes, 2),
            ("colours", S::SettingsColours, 2),
            ("colour_edit", S::SettingsColourEdit(crate::menu::ColourTarget::Accent), 1),
            ("fonts", S::SettingsFonts, 1),
            ("menu_pos", S::SettingsMenuPos, 1),
            ("sound", S::SettingsSound, 1),
            ("spooner", S::ObjectSpooner, 2),
            ("stats", S::LiveStatsBrowser, 2),
            ("engine", S::EngineTools, 2),
            ("hud", S::HudOptions, 2),
            ("veh_spawn", S::VehicleSpawner, 2),
            ("ped_spawn", S::PedSpawner, 2),
            ("weather", S::WeatherLighting, 2),
            ("cash", S::CashEditor, 1),
        ] {
            s.current_sub = sub;
            s.current_op = op;
            r.render(&s);
            let _ = crate::render::write_preview_bmp_over(&r.canvas, None, Default::default(), &dir.join(format!("{name}.bmp")));
        }
        // The HUD overlays with sample data: ESP marks, the radar and the info panel.
        crate::hook::esp::set_sample();
        s.is_open = false;
        r.render(&s);
        let _ = crate::render::write_preview_bmp_over(&r.canvas, None, Default::default(), &dir.join("hud.bmp"));
        crate::hook::esp::clear_sample();
    }

    /// `X3VICE_HIDDEN=<file>` lists upstream options that no page of ours shows: after an
    /// upstream update, anything new in it needs a home (or belongs in `drops`).
    #[test]
    fn dump_hidden() {
        let Ok(path) = std::env::var("X3VICE_HIDDEN") else { return };
        let s = state();
        let ours: Vec<String> = reachable(&s).into_iter().flat_map(|sub| build(&s, sub)).map(|it| key(&it)).collect();
        ON.set(false);
        let mut out = String::new();
        for sub in reachable(&s) {
            for it in s.build_items_raw(sub).iter().filter(|it| !it.is_break && !matches!(it.action, Action::None)) {
                let k = key(it);
                if !k.starts_with("OpenSub") && !ours.contains(&k) {
                    out += &format!("{sub:?}: {k}  [{}]
", it.label);
                }
            }
        }
        ON.set(true);
        std::fs::write(path, out).unwrap();
    }

    #[test]
    fn cut_corners_stay_cut_on_every_frame() {
        let _guard = crate::TEST_INPUT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut s = state();
        s.is_open = true;
        let mut r = crate::render::X3ViceRenderer::new();
        for frame in 0..3 {
            s.current_op = frame; // moving the selection is what a real frame does
            r.render(&s);
            // the card's top edge: first row with any pixel in the menu's column band
            let w = crate::CANVAS_W;
            let top = (0..crate::CANVAS_H).find(|y| (130..480).any(|x| r.canvas.pixels[y * w + x] >> 24 > 200)).unwrap();
            let right = (0..w).rev().find(|x| r.canvas.pixels[(top + 60) * w + x] >> 24 > 200).unwrap();
            let corner = r.canvas.pixels[(top + 2) * w + right - 2];
            assert_eq!(corner >> 24, 0, "frame {frame}: top-right corner not cut (pixel {corner:08x}, top {top}, right {right})");
        }
    }

    /// The description table is looked up by binary search: it must be sorted, without repeats.
    #[test]
    fn descriptions_are_sorted_by_key() {
        assert!(DESCS.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(DESCS.iter().all(|(_, d)| !d.is_empty() && !d.contains('!')));
    }

    /// `X3VICE_TREE=<file>` writes the whole menu as text, to read it in one go.
    #[test]
    fn dump_tree() {
        let mut descs = String::new();
        let Ok(path) = std::env::var("X3VICE_TREE") else { return };
        let mut s = state();
        let mut out = String::new();
        for sub in reachable(&s) {
            s.current_sub = sub;
            out += &format!("
## {} [{sub:?}]
", s.current_title());
            for it in build(&s, sub) {
                if !it.is_break && !it.description.is_empty() {
                    descs += &format!("{}\t{}\t{}\n", key(&it), it.label, it.description.replace(['\t', '\n'], " "));
                }
                out += &if it.is_break {
                    format!("  -- {}
", it.label)
                } else {
                    format!("  {}  <{}>
", it.label, key(&it))
                };
            }
        }
        // Beside it, every row's key, label and description, for rewriting descriptions.
        std::fs::write(format!("{path}.descs.tsv"), descs).unwrap();
        std::fs::write(path, out).unwrap();
    }
}
