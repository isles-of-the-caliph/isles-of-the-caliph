/* Loader ABI only: the fixture calls the Rust loader archive. */
typedef unsigned int U;
#define V(o) (*(U *)(base+(o)))
typedef struct {U magic,module,error,calls,menu_open,flags,pitch_limit;} Loader;
#define LOADER(base) ((Loader *)((base)+0x1966c0-0x45))
void extension_tick(char *,char *);
