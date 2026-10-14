/* Test-only libc substitutes; never linked into the game runtime. */
extern unsigned strlen(const char *);
static int strcmp(const char *a,const char *b){while(*a && *a==*b){a++;b++;}return (unsigned char)*a-(unsigned char)*b;}
static int memcmp(const void *aa,const void *bb,unsigned n){const unsigned char *a=aa,*b=bb;while(n--){if(*a!=*b)return *a-*b;a++;b++;}return 0;}
static void *memset(void *p,int c,unsigned n){unsigned char *b=p;while(n--)*b++=c;return p;}
static char *strstr(const char *hay,const char *needle){for(;*hay;hay++){unsigned i=0;while(needle[i] && hay[i]==needle[i])i++;if(!needle[i])return (char *)hay;}return !*needle?(char *)hay:0;}
