// Read-only Grim Dawn 1.3 pickup observer.
// MinHook: BSD-2-Clause. ItemReplicaInfo layout derived from MIT-licensed IAGD.
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <mmsystem.h>
#include <winsock2.h>
#include <ws2tcpip.h>
#include <cstdint>
#include <cstdio>
#include <cstring>

namespace {
constexpr unsigned short IPC_PORT = 39741;
constexpr char ADD_DROP[] = "?AddItem@InventorySack@GAME@@QEAA_NPEAVItem@2@_N1@Z";
constexpr char ADD_AT[] = "?AddItem@InventorySack@GAME@@QEAA_NAEBVVec2@2@PEAVItem@2@_N@Z";
constexpr char GET_REPLICA[] = "?GetItemReplicaInfo@Item@GAME@@UEBAXAEAUItemReplicaInfo@2@@Z";
constexpr char SET_REPLICA[] = "?SetItemReplicaInfo@Item@GAME@@QEAAXAEBUItemReplicaInfo@2@@Z";
constexpr char GAME_ENGINE_GLOBAL[] = "?gGameEngine@GAME@@3PEAVGameEngine@1@EA";
constexpr char GET_MAIN_PLAYER[] = "?GetMainPlayer@GameEngine@GAME@@QEBAPEAVPlayer@2@XZ";
constexpr char GET_PLAYER_SACK[] = "?GetSack@Player@GAME@@QEAAPEAVInventorySack@2@H@Z";
constexpr int PLAYER_SACK_COUNT = 6;
constexpr char PLAYER_ADD[] = "?AddItem@PlayerInventoryCtrl@GAME@@QEAA_NI_N@Z";
constexpr char PLAYER_ADD_AT[] = "?AddItem@PlayerInventoryCtrl@GAME@@QEAA_NVVec2@2@IH_N@Z";
constexpr char PICKUP_ACTION_CTOR[] = "??0PickUpAction@GAME@@QEAA@II@Z";
constexpr char PICKUP_COMMAND_CTOR[] = "??0CharPickUpConfigCmd@GAME@@QEAA@II@Z";
constexpr char PLAYER_ATTACH_ITEM[] = "?AttachItemAction@Player@GAME@@UEAAXIW4EquipLocations@2@_N@Z";

struct MsvcString {
    union { char small[16]; const char* pointer; } storage;
    uint64_t size;
    uint64_t capacity;
    void init() { std::memset(this, 0, sizeof(*this)); capacity = 15; }
    const char* data() const { return capacity < 16 ? storage.small : storage.pointer; }
};

struct Vec3 { float x, y, z; };
struct Vec2 { float x, y; };
struct alignas(8) ItemReplicaInfo {
    uint32_t id; uint32_t padding0;
    MsvcString baseRecord, prefixRecord, suffixRecord;
    uint32_t seed; uint32_t padding1;
    MsvcString modifierRecord, materiaRecord, relicBonus;
    uint32_t relicSeed; uint32_t padding2;
    MsvcString enchantmentRecord;
    uint32_t enchantmentLevel, enchantmentSeed;
    MsvcString transmuteRecord, ascendant1, ascendant2;
    uint32_t var1; Vec3 velocity; uint32_t owner, unknownDropData, stackSize;
    uint32_t seedRerolls, affixRerolls, unknownFoaField1, unknownFoaField2;
    void init() {
        std::memset(this, 0, sizeof(*this));
        baseRecord.init(); prefixRecord.init(); suffixRecord.init(); modifierRecord.init();
        materiaRecord.init(); relicBonus.init(); enchantmentRecord.init(); transmuteRecord.init();
        ascendant1.init(); ascendant2.init();
    }
};
static_assert(sizeof(MsvcString) == 0x20, "MSVC string bridge layout mismatch");
static_assert(sizeof(ItemReplicaInfo) == 0x190, "Grim Dawn 1.3 replica layout mismatch");

using AddDropFn = bool(__fastcall*)(void*, void*, bool, bool);
using AddAtFn = bool(__fastcall*)(void*, const void*, void*, bool);
using GetReplicaFn = void(__fastcall*)(void*, ItemReplicaInfo&);
using SetReplicaFn = void(__fastcall*)(void*, const ItemReplicaInfo&);
using GetMainPlayerFn = void*(__fastcall*)(void*);
using GetPlayerSackFn = void*(__fastcall*)(void*, int);
using PlayerAddFn = bool(__fastcall*)(void*, uint32_t, bool);
using PlayerAddAtFn = bool(__fastcall*)(void*, Vec2, uint32_t, int, bool);
using PickupCtorFn = void*(__fastcall*)(void*, uint32_t, uint32_t);
using PlayerAttachItemFn = void(__fastcall*)(void*, uint32_t, int, bool);
AddDropFn originalAddDrop = nullptr;
AddAtFn originalAddAt = nullptr;
GetReplicaFn getReplica = nullptr;
SetReplicaFn originalSetReplica = nullptr;
void** gameEngineGlobal = nullptr;
GetMainPlayerFn getMainPlayer = nullptr;
GetPlayerSackFn getPlayerSack = nullptr;
PlayerAddFn originalPlayerAdd = nullptr;
PlayerAddAtFn originalPlayerAddAt = nullptr;
PickupCtorFn originalPickupActionCtor = nullptr;
PickupCtorFn originalPickupCommandCtor = nullptr;
PlayerAttachItemFn originalPlayerAttachItem = nullptr;
SOCKET socketHandle = INVALID_SOCKET;
sockaddr_in receiver{};
DWORD lastId = 0, lastSeed = 0, lastTick = 0;
char hookLogPath[MAX_PATH]{};
thread_local unsigned int playerAddDepth = 0;
struct CachedItem {
    uint32_t id, seed, stackSize, seedRerolls, affixRerolls;
    char base[512], prefix[512], suffix[512], modifier[512], materia[512];
};
// GetItemReplicaInfo is called repeatedly for the same objects while character
// equipment initializes. Keying by ID prevents those duplicates from evicting
// inventory replicas before a later AttachItemAction references them.
constexpr size_t CACHE_SIZE = 16384;
CachedItem itemCache[CACHE_SIZE]{};
SRWLOCK cacheLock = SRWLOCK_INIT;
volatile DWORD pickupCaptureUntil = 0;
volatile LONG pickupCaptureEmitted = 1;
volatile LONG pickupCaptureItemId = 0;

extern "C" int MH_Initialize();
extern "C" int MH_CreateHook(void*, void*, void**);
extern "C" int MH_EnableHook(void*);

void sendMessage(const char* message) {
    if (socketHandle == INVALID_SOCKET) return;
    sendto(socketHandle, message, static_cast<int>(std::strlen(message)), 0,
        reinterpret_cast<const sockaddr*>(&receiver), sizeof(receiver));
}

void logLine(const char* message) {
    HANDLE file = CreateFileA(hookLogPath, FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE,
        nullptr, OPEN_ALWAYS, FILE_ATTRIBUTE_NORMAL, nullptr);
    if (file == INVALID_HANDLE_VALUE) return;
    DWORD written = 0;
    WriteFile(file, message, static_cast<DWORD>(std::strlen(message)), &written, nullptr);
    WriteFile(file, "\r\n", 2, &written, nullptr);
    CloseHandle(file);
}

void cacheReplica(const ItemReplicaInfo& replica) {
    if (!replica.id || !replica.baseRecord.data() || !replica.baseRecord.data()[0]) return;
    AcquireSRWLockExclusive(&cacheLock);
    CachedItem& cached = itemCache[replica.id % CACHE_SIZE];
    cached.id = replica.id; cached.seed = replica.seed; cached.stackSize = replica.stackSize;
    cached.seedRerolls = replica.seedRerolls; cached.affixRerolls = replica.affixRerolls;
    auto copy = [](char* out, size_t size, const char* value) {
        std::snprintf(out, size, "%s", value ? value : "");
    };
    copy(cached.base, sizeof(cached.base), replica.baseRecord.data());
    copy(cached.prefix, sizeof(cached.prefix), replica.prefixRecord.data());
    copy(cached.suffix, sizeof(cached.suffix), replica.suffixRecord.data());
    copy(cached.modifier, sizeof(cached.modifier), replica.modifierRecord.data());
    copy(cached.materia, sizeof(cached.materia), replica.materiaRecord.data());
    ReleaseSRWLockExclusive(&cacheLock);
}

void captureReplicaAfterPickup(const ItemReplicaInfo& replica, const char* source) {
    DWORD now = GetTickCount();
    if (!replica.baseRecord.data() || !replica.baseRecord.data()[0] ||
        replica.id != static_cast<uint32_t>(pickupCaptureItemId) ||
        static_cast<LONG>(pickupCaptureUntil - now) <= 0 ||
        InterlockedCompareExchange(&pickupCaptureEmitted, 1, 0) != 0) return;
    char message[4096];
    std::snprintf(message, sizeof(message), "GD_ITEM\t%s\t%s\t%s\t%u\t%u\t%s\t%s\t%u\t%u\tpickup-correlated",
        replica.baseRecord.data(), replica.prefixRecord.data(), replica.suffixRecord.data(),
        replica.seed, replica.stackSize, replica.modifierRecord.data(), replica.materiaRecord.data(),
        replica.seedRerolls, replica.affixRerolls);
    sendMessage(message);
    char diagnostic[1024];
    std::snprintf(diagnostic, sizeof(diagnostic),
        "Pickup temporal match [%s] replicaId=%u base=%s prefix=%s suffix=%s",
        source, replica.id, replica.baseRecord.data(), replica.prefixRecord.data(), replica.suffixRecord.data());
    logLine(diagnostic);
}

void __fastcall hookedGetReplica(void* item, ItemReplicaInfo& replica) {
    getReplica(item, replica);
    cacheReplica(replica);
    captureReplicaAfterPickup(replica, "get");
}

void __fastcall hookedSetReplica(void* item, const ItemReplicaInfo& replica) {
    cacheReplica(replica);
    captureReplicaAfterPickup(replica, "set");
    originalSetReplica(item, replica);
}

bool emitCachedPickup(uint32_t firstId, uint32_t secondId) {
    CachedItem found{};
    bool matched = false;
    AcquireSRWLockShared(&cacheLock);
    const CachedItem& first = itemCache[firstId % CACHE_SIZE];
    const CachedItem& second = itemCache[secondId % CACHE_SIZE];
    if (first.id == firstId) {
        found = first; matched = true;
    } else if (second.id == secondId) {
        found = second; matched = true;
    }
    ReleaseSRWLockShared(&cacheLock);
    if (!matched) return false;
    char message[4096];
    std::snprintf(message, sizeof(message), "GD_ITEM\t%s\t%s\t%s\t%u\t%u\t%s\t%s\t%u\t%u\tpickup-action",
        found.base, found.prefix, found.suffix, found.seed, found.stackSize,
        found.modifier, found.materia, found.seedRerolls, found.affixRerolls);
    sendMessage(message);
    char diagnostic[768];
    std::snprintf(diagnostic, sizeof(diagnostic), "Pickup cache match id=%u base=%s", found.id, found.base);
    logLine(diagnostic);
    return true;
}

bool emitCachedEquipment(uint32_t itemId, int equipLocation) {
    CachedItem found{};
    bool matched = false;
    AcquireSRWLockShared(&cacheLock);
    const CachedItem& cached = itemCache[itemId % CACHE_SIZE];
    if (cached.id == itemId) { found = cached; matched = true; }
    ReleaseSRWLockShared(&cacheLock);
    if (!matched) return false;
    char message[4096];
    std::snprintf(message, sizeof(message), "GD_EQUIP\t%s\t%s\t%s\t%u\t%u\t%s\t%s\t%u\t%u\t%d",
        found.base, found.prefix, found.suffix, found.seed, found.stackSize,
        found.modifier, found.materia, found.seedRerolls, found.affixRerolls, equipLocation);
    sendMessage(message);
    char diagnostic[768];
    std::snprintf(diagnostic, sizeof(diagnostic),
        "Equipment cache match id=%u location=%d base=%s", found.id, equipLocation, found.base);
    logLine(diagnostic);
    return true;
}

void __fastcall hookedPlayerAttachItem(void* self, uint32_t itemId, int equipLocation, bool alternate) {
    originalPlayerAttachItem(self, itemId, equipLocation, alternate);
    if (!emitCachedEquipment(itemId, equipLocation)) {
        char diagnostic[256];
        std::snprintf(diagnostic, sizeof(diagnostic),
            "Equipment event missing cached replica id=%u location=%d alternate=%u",
            itemId, equipLocation, alternate ? 1u : 0u);
        logLine(diagnostic);
    }
}

bool isPlayerInventorySack(void* sack) {
    if (!sack || !gameEngineGlobal || !*gameEngineGlobal || !getMainPlayer || !getPlayerSack)
        return false;
    void* player = getMainPlayer(*gameEngineGlobal);
    if (!player) return false;
    for (int index = 0; index < PLAYER_SACK_COUNT; ++index) {
        if (getPlayerSack(player, index) == sack) return true;
    }
    return false;
}

void emitItem(void* sack, void* item, const char* source) {
    // Ground pickup enters through PlayerInventoryCtrl::AddItem. Its nested sack
    // call is the reliable discriminator; sack pointers alone include world and
    // temporary containers and vary across inventory initialization.
    if (playerAddDepth == 0 && !isPlayerInventorySack(sack)) return;
    if (!item || !getReplica) {
        logLine("Inventory AddItem intercepted without a readable item");
        return;
    }
    thread_local ItemReplicaInfo replica;
    thread_local bool initialized = false;
    if (!initialized) { replica.init(); initialized = true; }
    getReplica(item, replica);
    DWORD now = GetTickCount();
    if (replica.id == lastId && replica.seed == lastSeed && now - lastTick < 250) return;
    lastId = replica.id; lastSeed = replica.seed; lastTick = now;
    char message[4096];
    std::snprintf(message, sizeof(message), "GD_ITEM\t%s\t%s\t%s\t%u\t%u\t%s\t%s\t%u\t%u\t%s",
        replica.baseRecord.data(), replica.prefixRecord.data(), replica.suffixRecord.data(),
        replica.seed, replica.stackSize, replica.modifierRecord.data(), replica.materiaRecord.data(),
        replica.seedRerolls, replica.affixRerolls, source);
    char diagnostic[4608];
    std::snprintf(diagnostic, sizeof(diagnostic),
        "Item event [%s] id=%u seed=%u stack=%u base=%s prefix=%s suffix=%s",
        source, replica.id, replica.seed, replica.stackSize, replica.baseRecord.data(),
        replica.prefixRecord.data(), replica.suffixRecord.data());
    logLine(diagnostic);
    sendMessage(message);
}

bool __fastcall hookedPlayerAdd(void* self, uint32_t itemId, bool unknown) {
    char diagnostic[256];
    std::snprintf(diagnostic, sizeof(diagnostic),
        "PlayerInventoryCtrl::AddItem(simple) enter ctrl=%p itemId=%u flag=%u",
        self, itemId, unknown ? 1u : 0u);
    logLine(diagnostic);
    ++playerAddDepth;
    bool result = originalPlayerAdd(self, itemId, unknown);
    --playerAddDepth;
    std::snprintf(diagnostic, sizeof(diagnostic),
        "PlayerInventoryCtrl::AddItem(simple) exit itemId=%u result=%u",
        itemId, result ? 1u : 0u);
    logLine(diagnostic);
    return result;
}

bool __fastcall hookedPlayerAddAt(void* self, Vec2 position, uint32_t itemId, int sackIndex, bool unknown) {
    char diagnostic[320];
    std::snprintf(diagnostic, sizeof(diagnostic),
        "PlayerInventoryCtrl::AddItem(positioned) enter ctrl=%p pos=(%.1f,%.1f) itemId=%u sack=%d flag=%u",
        self, position.x, position.y, itemId, sackIndex, unknown ? 1u : 0u);
    logLine(diagnostic);
    ++playerAddDepth;
    bool result = originalPlayerAddAt(self, position, itemId, sackIndex, unknown);
    --playerAddDepth;
    std::snprintf(diagnostic, sizeof(diagnostic),
        "PlayerInventoryCtrl::AddItem(positioned) exit itemId=%u result=%u",
        itemId, result ? 1u : 0u);
    logLine(diagnostic);
    return result;
}

void* __fastcall hookedPickupActionCtor(void* self, uint32_t firstId, uint32_t secondId) {
    char diagnostic[256];
    std::snprintf(diagnostic, sizeof(diagnostic),
        "PickUpAction created this=%p firstId=%u secondId=%u", self, firstId, secondId);
    logLine(diagnostic);
    InterlockedExchange(&pickupCaptureItemId, static_cast<LONG>(secondId));
    pickupCaptureUntil = GetTickCount() + 5000;
    InterlockedExchange(&pickupCaptureEmitted, 0);
    void* result = originalPickupActionCtor(self, firstId, secondId);
    if (emitCachedPickup(firstId, secondId)) InterlockedExchange(&pickupCaptureEmitted, 1);
    else logLine("PickUpAction armed temporal replica capture");
    return result;
}

void* __fastcall hookedPickupCommandCtor(void* self, uint32_t firstId, uint32_t secondId) {
    char diagnostic[256];
    std::snprintf(diagnostic, sizeof(diagnostic),
        "CharPickUpConfigCmd created this=%p firstId=%u secondId=%u", self, firstId, secondId);
    logLine(diagnostic);
    return originalPickupCommandCtor(self, firstId, secondId);
}

bool __fastcall hookedAddDrop(void* self, void* item, bool findPosition, bool skipSound) {
    // Read before forwarding: the game may consume or repurpose Item after AddItem.
    emitItem(self, item, "player-drop");
    return originalAddDrop(self, item, findPosition, skipSound);
}
bool __fastcall hookedAddAt(void* self, const void* position, void* item, bool skipSound) {
    emitItem(self, item, "player-positioned");
    return originalAddAt(self, position, item, skipSound);
}

DWORD WINAPI initializeHook(void*) {
    logLine("Pickup observer initialization started");
    HMODULE game = nullptr;
    for (int attempt = 0; attempt < 600 && !game; ++attempt) { game = GetModuleHandleW(L"Game.dll"); Sleep(100); }
    if (!game) { logLine("Game.dll not found"); sendMessage("GD_STATUS\tGame.dll not found"); return 1; }
    auto addDrop = reinterpret_cast<void*>(GetProcAddress(game, ADD_DROP));
    auto addAt = reinterpret_cast<void*>(GetProcAddress(game, ADD_AT));
    auto playerAdd = reinterpret_cast<void*>(GetProcAddress(game, PLAYER_ADD));
    auto playerAddAt = reinterpret_cast<void*>(GetProcAddress(game, PLAYER_ADD_AT));
    auto pickupActionCtor = reinterpret_cast<void*>(GetProcAddress(game, PICKUP_ACTION_CTOR));
    auto pickupCommandCtor = reinterpret_cast<void*>(GetProcAddress(game, PICKUP_COMMAND_CTOR));
    auto playerAttachItem = reinterpret_cast<void*>(GetProcAddress(game, PLAYER_ATTACH_ITEM));
    auto getReplicaTarget = reinterpret_cast<void*>(GetProcAddress(game, GET_REPLICA));
    auto setReplicaTarget = reinterpret_cast<void*>(GetProcAddress(game, SET_REPLICA));
    gameEngineGlobal = reinterpret_cast<void**>(GetProcAddress(game, GAME_ENGINE_GLOBAL));
    getMainPlayer = reinterpret_cast<GetMainPlayerFn>(GetProcAddress(game, GET_MAIN_PLAYER));
    getPlayerSack = reinterpret_cast<GetPlayerSackFn>(GetProcAddress(game, GET_PLAYER_SACK));
    if (!addDrop || !addAt || !playerAddAt || !pickupActionCtor || !pickupCommandCtor ||
        !getReplicaTarget || !setReplicaTarget || !gameEngineGlobal || !getMainPlayer || !getPlayerSack) {
        logLine("Required Game.dll exports unavailable"); sendMessage("GD_STATUS\tUnsupported Game.dll exports"); return 2;
    }
    if (MH_Initialize() != 0 ||
        MH_CreateHook(addDrop, reinterpret_cast<void*>(&hookedAddDrop), reinterpret_cast<void**>(&originalAddDrop)) != 0 ||
        MH_CreateHook(addAt, reinterpret_cast<void*>(&hookedAddAt), reinterpret_cast<void**>(&originalAddAt)) != 0 ||
        MH_CreateHook(playerAddAt, reinterpret_cast<void*>(&hookedPlayerAddAt), reinterpret_cast<void**>(&originalPlayerAddAt)) != 0 ||
        MH_CreateHook(getReplicaTarget, reinterpret_cast<void*>(&hookedGetReplica), reinterpret_cast<void**>(&getReplica)) != 0 ||
        MH_CreateHook(setReplicaTarget, reinterpret_cast<void*>(&hookedSetReplica), reinterpret_cast<void**>(&originalSetReplica)) != 0 ||
        MH_CreateHook(pickupActionCtor, reinterpret_cast<void*>(&hookedPickupActionCtor), reinterpret_cast<void**>(&originalPickupActionCtor)) != 0 ||
        MH_CreateHook(pickupCommandCtor, reinterpret_cast<void*>(&hookedPickupCommandCtor), reinterpret_cast<void**>(&originalPickupCommandCtor)) != 0 ||
        MH_EnableHook(addDrop) != 0 || MH_EnableHook(addAt) != 0 ||
        MH_EnableHook(playerAddAt) != 0 || MH_EnableHook(getReplicaTarget) != 0 || MH_EnableHook(setReplicaTarget) != 0 || MH_EnableHook(pickupActionCtor) != 0 ||
        MH_EnableHook(pickupCommandCtor) != 0) {
        logLine("MinHook initialization failed"); sendMessage("GD_STATUS\tHook initialization failed"); return 3;
    }
    if (playerAdd) {
        if (MH_CreateHook(playerAdd, reinterpret_cast<void*>(&hookedPlayerAdd), reinterpret_cast<void**>(&originalPlayerAdd)) != 0 ||
            MH_EnableHook(playerAdd) != 0) {
            logLine("Optional simple PlayerInventoryCtrl hook unavailable");
        }
    } else {
        logLine("Optional simple PlayerInventoryCtrl export unavailable");
    }
    if (playerAttachItem) {
        if (MH_CreateHook(playerAttachItem, reinterpret_cast<void*>(&hookedPlayerAttachItem), reinterpret_cast<void**>(&originalPlayerAttachItem)) != 0 ||
            MH_EnableHook(playerAttachItem) != 0) {
            logLine("Optional Player::AttachItemAction hook unavailable");
        } else {
            logLine("Live equipment observer active");
        }
    } else {
        logLine("Optional Player::AttachItemAction export unavailable");
    }
    logLine("Pickup observer active");
    for (;;) { sendMessage("GD_STATUS\tPickup observer active"); Sleep(2000); }
    return 0;
}

HMODULE realWinmm = nullptr;
template <typename T> T realProc(const char* name) {
    if (!realWinmm) {
        wchar_t system[MAX_PATH]; GetSystemDirectoryW(system, MAX_PATH);
        wcscat_s(system, L"\\winmm.dll"); realWinmm = LoadLibraryW(system);
    }
    return reinterpret_cast<T>(GetProcAddress(realWinmm, name));
}
}

extern "C" __declspec(dllexport) DWORD WINAPI timeGetTime() { return realProc<decltype(&timeGetTime)>("timeGetTime")(); }
extern "C" __declspec(dllexport) MMRESULT WINAPI timeBeginPeriod(UINT value) { return realProc<decltype(&timeBeginPeriod)>("timeBeginPeriod")(value); }
extern "C" __declspec(dllexport) MMRESULT WINAPI timeEndPeriod(UINT value) { return realProc<decltype(&timeEndPeriod)>("timeEndPeriod")(value); }

BOOL WINAPI DllMain(HINSTANCE instance, DWORD reason, void*) {
    if (reason == DLL_PROCESS_ATTACH) {
        DisableThreadLibraryCalls(instance);
        GetModuleFileNameA(instance, hookLogPath, MAX_PATH);
        char* separator = std::strrchr(hookLogPath, '\\');
        if (separator) std::strcpy(separator + 1, "gd-item-hook.log");
        WSADATA data{};
        if (WSAStartup(MAKEWORD(2, 2), &data) == 0) {
            socketHandle = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP);
            receiver.sin_family = AF_INET; receiver.sin_port = htons(IPC_PORT);
            receiver.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
        }
        CreateThread(nullptr, 0, initializeHook, nullptr, 0, nullptr);
    }
    return TRUE;
}
