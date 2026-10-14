#include "enemy_catalog.h"
/* Native category 13, skill2 values 1..15. Names follow str_enemy_01..15. */
static const char names[ISLES_CATALOG_COUNT][18]={
 "Spider","Scorpion","Ghoul","Snake","Automaton","Roc","Manticore","Orek",
 "Necromancer","Ancient One","Rat","Cave Spider","Albino Spider","Serpent Man","Squid"
};
const char *isles_enemy_name(int index){return index>=0 && index<ISLES_CATALOG_COUNT?names[index]:"Unknown";}
int isles_enemy_index(int category,int species){return category==13 && species>=1 && species<=15?species-1:-1;}
