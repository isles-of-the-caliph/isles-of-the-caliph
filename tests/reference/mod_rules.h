#ifndef ISLES_MOD_RULES_H
#define ISLES_MOD_RULES_H
/* Engine-independent rules. Times are milliseconds of active gameplay.
 * Values supplied by the adapter are plain integers, not engine fixed point. */
typedef unsigned int IslesU32;
#define ISLES_SCHEMA 2
#define ISLES_ENEMY_TYPES 128
#define ISLES_PENALTY_STEP 60000u
#define ISLES_PENALTY_MAX 900000u
#define ISLES_DEFAULT_FEATURES 127u

enum IslesFeature {
    ISLES_FREE_MOVEMENT=1, ISLES_MOUSE_LOOK=2, ISLES_MENU_MOUSE=4,
    ISLES_CURSOR_CAPTURE=8, ISLES_FLIGHT=16, ISLES_LIGHTING=32,
    ISLES_MINIMAP_BELOW=64
};
enum IslesBoost { ISLES_HP, ISLES_STAMINA, ISLES_SILVER };
typedef struct {
    IslesU32 features;
    int sensitivity_milli, speed_milli, invert_y, pitch_limit;
    int flight_key, lighting_key;
} IslesSettings;
typedef struct {
    IslesU32 schema, profile_id_lo, profile_id_hi;
    IslesSettings settings;
    IslesU32 defeated[ISLES_ENEMY_TYPES/32];
    IslesU32 completed, god_mode, penalty_ms;
} IslesProfile;
typedef struct { int health, max_health, stamina, max_stamina, silver; } IslesResources;
typedef struct {
    int loaded, alive, focused, menu, loading, dialogue;
} IslesActivity;
void isles_defaults(IslesProfile *p, IslesU32 id_lo, IslesU32 id_hi);
int isles_valid(const IslesProfile *p);
int isles_active(IslesActivity a);
void isles_tick(IslesProfile *p, IslesU32 elapsed_ms, IslesActivity a);
int isles_boost(IslesProfile *p, IslesResources *r, enum IslesBoost kind);
int isles_set_god(IslesProfile *p, int enabled);
void isles_complete(IslesProfile *p);
void isles_defeat(IslesProfile *p, int enemy_type, int player_credit);
int isles_can_spawn(const IslesProfile *p, int enemy_type);
int isles_penalized(const IslesProfile *p);
int isles_speed(const IslesProfile *p);
int isles_timer(const IslesProfile *p, char out[6]);
int isles_can_spend(const IslesProfile *p, int available, int amount);
int isles_spend(const IslesProfile *p, int available, int amount);
int isles_damage(const IslesProfile *p, int health, int amount);
#endif
