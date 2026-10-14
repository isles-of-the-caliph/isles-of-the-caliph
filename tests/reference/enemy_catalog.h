#ifndef ISLES_ENEMY_CATALOG_H
#define ISLES_ENEMY_CATALOG_H
#define ISLES_CATALOG_COUNT 15
const char *isles_enemy_name(int index);
int isles_enemy_index(int category,int species);
int isles_spawn_native(char *base,int index);
const char *isles_spawn_message(void);
#endif
