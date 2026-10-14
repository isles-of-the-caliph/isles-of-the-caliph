/* Windows functions in the game's resolved import table use stdcall and native
 * integers. Engine variables use 22.10 fixed point. */
#define WIN0(o) ((int (__attribute__((stdcall)) *)(void))V(o))
#define WIN1(o) ((int (__attribute__((stdcall)) *)(void *))V(o))
#define WIN2(o) ((int (__attribute__((stdcall)) *)(int,void *))V(o))
static int menu_context(char *base) {
    return V(S_menu_on) || V(S_inv_on) || V(S_map_on)
        || panel(base,S_quest_pan) || panel(base,S_config_pan)
        || panel(base,S_intro_pan) || panel(base,0x2688c) || panel(base,0x26890);
}
static void init_state(State *s) {
    if(s->magic==0x43414c4d) return;
    int *p=(int *)s; for(int i=0;i<(int)sizeof(*s)/4;i++) p[i]=0;
    s->magic=0x43414c4d; s->enabled=1;
}
/* Return a one-based row, or zero for a gap/outside the target. */
static int hit_rows(int x,int y,int left,int top,int width,int step,int height,int count) {
    if(x<left || x>=left+width || y<top || y>=top+step*count) return 0;
    return (y-top)%step<height ? (y-top)/step+1 : 0;
}
static void ui_mouse(char *base) {
    State *s=(State *)(base+0x196600-0x45); init_state(s);
    s->click=s->back=0;
    int hwnd=*P(S_hWnd);
    int focused=key(base,S_window_focus) && hwnd && WIN0(S_GetForegroundWindow)()==hwnd;
    int left=key(base,S_mouse_left),right=key(base,S_mouse_right);
    if(!focused) {
        if(s->clipped) WIN1(S_ClipCursor)((void *)0);
        s->clipped=0; s->focused=0; s->left=left; s->right=right;
        s->active=0;
        return;
    }
    int rect[4],origin[2]={0,0},point[2];
    if(!WIN2(S_GetClientRect)(hwnd,rect) || !WIN2(S_ClientToScreen)(hwnd,origin)) return;
    int width=rect[2],height=rect[3]; if(width<=0 || height<=0) return;
    int context=menu_context(base);
    int capture=s->enabled;
#ifdef ISLES_RUNTIME
    capture=capture && isles_feature(ISLES_CURSOR_CAPTURE);
#endif
    if(capture) {
        rect[0]+=origin[0];rect[1]+=origin[1];rect[2]+=origin[0];rect[3]+=origin[1];
        s->clipped=WIN1(S_ClipCursor)(rect)!=0;
    } else if(s->clipped) { WIN1(S_ClipCursor)((void *)0); s->clipped=0; }
    *P(S_enable_mouse)=1024;
    if(context || !s->enabled) {
        *P(S_mouse_mode)=2048;
        *P(S_mouse_map)=V(S_mouse_arrow);
    } else *P(S_mouse_mode)=0;
    if(!WIN1(S_GetCursorPos)(point)) return;
    int x=(point[0]-origin[0])*640/width, y=(point[1]-origin[1])*360/height;
    if(context || !s->enabled) {
        Vec *pos=(Vec *)P(S_mouse_pos);
        /* The supplied arrow bitmap's tip is inset by (15,16) pixels. */
        pos->x=(point[0]-origin[0]-15)*1024;pos->y=(point[1]-origin[1]-16)*1024;
    }
    int clicked=left && !s->left && s->focused && context && s->ui_context;
    int moved=x!=s->mx || y!=s->my;
    s->back=right && !s->right && s->focused && context && s->ui_context;
    s->left=left;s->right=right;s->focused=1;s->ui_context=context;s->mx=x;s->my=y;
    if(!context) return;
#ifdef ISLES_RUNTIME
    if(!isles_feature(ISLES_MENU_MOUSE) || isles_menu_visible()){s->click=s->back=0;return;}
#endif
    int mode=V(S_menu_on)/1024, selection=0;
    if(panel(base,S_intro_pan)) { s->click=clicked; return; }
    if(V(S_inv_on) && !mode) {
        int col=hit_rows(y,x,31,31,246,41,40,6);
        int row=hit_rows(x,y,31,31,246,41,40,6);
        if(col && row && (moved || clicked)) {
            V(0x2907c)=(31+(col-1)*41)*1024;
            V(0x29080)=(31+(row-1)*41)*1024;
            V(S_selected_slot)=((row-1)*6+col)*1024;
            ((void (*)(int,int,int,int,int,int))V(0x5d0))(0,0,0,0,0,0);
        }
        s->click=clicked && col && row;
        return;
    }
    if(panel(base,S_config_pan)) { s->click=clicked; return; }
    if(mode==1) {
        selection=hit_rows(x,y,154,155,332,27,23,5);
        if(selection==3 && !V(S_game_start)) selection=0;
    } else if(mode==2 || mode==3) selection=hit_rows(x,y,226,123,187,23,21,5);
    else if(mode==4) {
        selection=hit_rows(x,y,67,98,247,20,19,6);
        int rightrow=hit_rows(x,y,315,98,252,20,19,5);
        if(rightrow) selection=rightrow+6;
    } else if(mode==6) {
        selection=hit_rows(x,y,67,88,247,20,19,8);
        int rightrow=hit_rows(x,y,315,88,252,20,19,8);
        if(rightrow) selection=rightrow+8;
    } else if(mode==7) selection=hit_rows(x,y,67,98,500,20,19,2);
    if(selection && (moved || clicked)) {
        V(S_menu_num)=selection*1024;
        ((void (*)(void))V(S_menu_position))();
    }
    s->click=clicked && selection;
}
