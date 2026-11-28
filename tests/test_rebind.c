#include "controller.c"
static char memory[0x196700];
static int values[16];
static int fail;
#define CHECK(expr) do { if (!(expr)) fail++; } while(0)
void _start(void) {
    char *base=memory;
    int offsets[]={S_window_focus,S_key_r,S_key_space,S_mouse_left,S_mouse_right,
                   S_key_cuu,S_key_cud,S_key_cul,S_key_cur};
    for(int i=0;i<9;i++) P(offsets[i])=&values[i];
    State *s=(State *)(base+0x196600-0x45);
    s->magic=0x43414c4d; s->enabled=s->active=1;
    V(S_player_health)=1024; values[0]=1024;
    for(int kind=0;kind<6;kind++) {
        CHECK(rebind(base,1024,kind)==1024);
        CHECK(rebind(base,0,kind)==0);
    }
    for(int i=1;i<9;i++) {
        values[i]=1024;
        int kind=i<5 ? (i==2 || i==4) : i-3;
#ifdef ISLES_RUST_FIXTURE
        CHECK(rebind(base,0,kind)==(i==1?0:1024));
        if(i==1)CHECK(rebind(base,1024,kind)==0); /* R cannot activate attack */
#else
        CHECK(rebind(base,0,kind)==1024);
#endif
        values[0]=0; CHECK(rebind(base,0,kind)==0); values[0]=1024;
        values[i]=0;
    }
    for(int i=3;i<=4;i++) {
        values[i]=1024;
        V(S_menu_on)=1024; CHECK(rebind(base,0,i-3)==0); V(S_menu_on)=0;
        V(S_inv_on)=1024; CHECK(rebind(base,0,i-3)==0); V(S_inv_on)=0;
        s->enabled=0; CHECK(rebind(base,0,i-3)==0); s->enabled=1;
        CHECK(rebind(base,0,i-3)==1024);
        values[i]=0; CHECK(rebind(base,0,i-3)==0);
    }
    __asm__ volatile("int $0x80" : : "a"(1),"b"(fail));
    __builtin_unreachable();
}
