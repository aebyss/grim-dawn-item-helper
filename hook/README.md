# Read-only pickup hook

`winmm.dll` is a Windows x64 proxy DLL for Grim Dawn 1.3 under Proton. It forwards the three WINMM functions imported by the game, hooks the two exported `GAME::InventorySack::AddItem` overloads, and sends successful item additions as UDP datagrams to `127.0.0.1:39741`.

It does not suppress or alter an inventory call and does not write save data.

The item message format is tab-separated:

`GD_ITEM base prefix suffix seed stack modifier component seed_rerolls affix_rerolls`

This implementation uses MinHook (BSD-2-Clause) and an `ItemReplicaInfo` ABI layout derived from Grim Dawn Item Assistant (MIT). See `THIRD_PARTY_NOTICES.md`.

