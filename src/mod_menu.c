#include "mod_menu.h"
#include "enemy_catalog.h"
#include "shortcuts.h"
static void copy(char *out,const char *s){while((*out++=*s++));}
static void number(char *out,int n){
    char tmp[12];int i=0;if(n<0){*out++='-';n=-n;}
    do{tmp[i++]=(char)('0'+n%10);n/=10;}while(n);
    while(i)*out++=tmp[--i];
    *out=0;
}
static void append(char *out,const char *s){while(*out)++out;copy(out,s);}
static void value(char *out,const char *label,int n){copy(out,label);while(*out)++out;number(out,n);}
void isles_menu_open(IslesMenu *m,const IslesProfile *p){
    m->open=1;m->clock_adjusted=0;
    m->movement_enabled=!!(p->settings.features&ISLES_FREE_MOVEMENT);
    if(!isles_menu_selectable(m,m->row))m->row=0;
    m->previous_buttons=0;m->binding=0;(void)p;
}
void isles_menu_cancel(IslesMenu *m){m->open=0;}
IslesRequest isles_menu_activate(IslesMenu *m,IslesProfile *p,IslesResources *r,int dir){
    IslesRequest q={ISLES_NONE,0};if(!m->open || !isles_menu_selectable(m,m->row))return q;
    dir=dir<0?-1:1;
    if(m->row==8){m->page=(m->page+dir+4)%4;return q;}
    if(m->row==9){IslesProfile defaults;isles_defaults(&defaults,1,1);p->settings=defaults.settings;m->movement_enabled=1;q.kind=ISLES_SAVE_SETTINGS;return q;}
    if(m->row==10){m->open=0;q.kind=ISLES_CLOSE;return q;}
    if(m->page==ISLES_CONTROLS){
        switch(m->row){
            case 0:
                m->movement_enabled=!(p->settings.features&ISLES_FREE_MOVEMENT);
                p->settings.features&=~(ISLES_FREE_MOVEMENT|ISLES_MOUSE_LOOK);
                if(m->movement_enabled)p->settings.features|=ISLES_FREE_MOVEMENT|ISLES_MOUSE_LOOK;
                break;
            case 2:p->settings.sensitivity_milli+=dir*10;
                if(p->settings.sensitivity_milli<1)p->settings.sensitivity_milli=1;
                if(p->settings.sensitivity_milli>2000)p->settings.sensitivity_milli=2000;
                break;
            case 3:p->settings.invert_y=!p->settings.invert_y;break;
            case 4:p->settings.pitch_limit+=dir*5;
                if(p->settings.pitch_limit<0)p->settings.pitch_limit=0;
                if(p->settings.pitch_limit>80)p->settings.pitch_limit=80;
                break;
            case 5:p->settings.speed_milli+=dir*1000;
                if(p->settings.speed_milli<1000)p->settings.speed_milli=1000;
                if(p->settings.speed_milli>128000)p->settings.speed_milli=128000;
                break;
            case 6:p->settings.features^=ISLES_MENU_MOUSE;break;
            case 7:p->settings.features^=ISLES_CURSOR_CAPTURE;break;
        }
    }else if(m->page==ISLES_WORLD){
        if(m->row==0 || m->row==1)m->binding=m->row+1;
        else if(m->row==2)p->settings.features^=ISLES_MINIMAP_BELOW;
        else if(m->row==3){m->clock_hour=(m->clock_hour+dir+24)%24;m->clock_adjusted=1;}
        else if(m->row==4){q.kind=ISLES_SET_TIME;q.value=m->clock_hour*60+m->clock_minute;}
    }else if(m->page==ISLES_ASSISTANCE){
        if(m->row>=0 && m->row<=2)isles_boost(p,r,(enum IslesBoost)m->row);
        else if(m->row==3)q.kind=ISLES_CLEANSE;
        else if(m->row==4)isles_set_god(p,!p->god_mode);
    }else if(m->page==ISLES_ENEMIES){
        if(m->row==0)m->enemy_type=(m->enemy_type+dir+ISLES_CATALOG_COUNT)%ISLES_CATALOG_COUNT;
        else if(m->row==1 && isles_can_spawn(p,m->enemy_type)){q.kind=ISLES_SPAWN;q.value=m->enemy_type;}
    }
    if(m->page==ISLES_CONTROLS || (m->page==ISLES_WORLD && m->row==2))q.kind=ISLES_SAVE_SETTINGS;
    return q;
}
int isles_menu_row_x(const IslesMenu *m,int row){
    if(row>=8)return row==8?82:row==9?310:510;
    return m->page==ISLES_CONTROLS && row>=2 && row<=5?330:82;
}
int isles_menu_row_y(const IslesMenu *m,int row){
    if(row>=8)return ISLES_MENU_Y+163;
    if(m->page==ISLES_CONTROLS){
        int index=row>=6?row-6:row==0?2:row-2;
        return ISLES_ROW_Y+index*29;
    }
    return ISLES_ROW_Y+row*18;
}
int isles_menu_hit(const IslesMenu *m,int x,int y){
    for(int row=0;row<11;row++){
        int rx=isles_menu_row_x(m,row),ry=isles_menu_row_y(m,row);
        int width=row==10?60:row>=8?190:m->page==ISLES_CONTROLS?232:470;
        int height=row<8 && m->page==ISLES_CONTROLS?29:18;
        if(isles_menu_selectable(m,row) && x>=rx && x<rx+width && y>=ry && y<ry+height)return row;
    }
    return -1;
}
int isles_menu_selectable(const IslesMenu *m,int row){
    if(row>=8 && row<=10)return 1;
    if(m->page==ISLES_CONTROLS)return row==0 || row==6 || row==7 || (m->movement_enabled && row>=2 && row<=5);
    int count=m->page==ISLES_WORLD?5:m->page==ISLES_ASSISTANCE?5:2;
    return row>=0 && row<count;
}
void isles_menu_move(IslesMenu *m,int direction){
    if(m->page==ISLES_CONTROLS){
        static const int order[]={6,7,0,2,3,4,5,8,9,10};
        int index=0;
        for(int i=0;i<10;i++)if(order[i]==m->row)index=i;
        do{index=(index+(direction<0?9:1))%10;}while(!isles_menu_selectable(m,order[index]));
        m->row=order[index];
    }else{
        do{m->row=(m->row+(direction<0?10:1))%11;}while(!isles_menu_selectable(m,m->row));
    }
}
int isles_menu_slider(IslesMenu *m,IslesProfile *p,int x){
    if(!m->movement_enabled || m->page!=ISLES_CONTROLS || (m->row!=2 && m->row!=4 && m->row!=5))return 0;
    x-=isles_menu_row_x(m,m->row)+5;
    if(x<0)x=0;
    if(x>180)x=180;
    int *v=m->row==2?&p->settings.sensitivity_milli:m->row==4?&p->settings.pitch_limit:&p->settings.speed_milli;
    int next=m->row==2?1+x*1999/180:m->row==4?x*80/180:(1+x*127/180)*1000;
    if(*v==next)return 0;
    *v=next;return 1;
}
static void toggle(char *s,const char *label,int on){copy(s,label);append(s,on?"On":"Off");}
void isles_menu_render(const IslesMenu *m,const IslesProfile *p,IslesPainter paint){
    if(!m->open)return;
    paint.background(paint.context,ISLES_MENU_X,ISLES_MENU_Y,ISLES_MENU_W,ISLES_MENU_H);
    static const char pages[4][12]={"Movement","Environment","Cheats","Enemies"};
    char heading[64];copy(heading,"Isles of the Caliph - ");append(heading,pages[m->page]);
    paint.text(paint.context,82,ISLES_MENU_Y+24,heading,0,0);
    paint.text(paint.context,454,ISLES_FOOTER_Y,"v0.1.3 [Alpha]",0,0);
    for(int row=0;row<11;row++){
        if(m->page==ISLES_CONTROLS && !isles_menu_selectable(m,row))continue;
        char text[96];text[0]=0;int disabled=0;
        if(row==8)copy(text,"Previous / Next Page");
        else if(row==9)copy(text,"Restore Defaults");
        else if(row==10)copy(text,"Close");
        else if(m->page==ISLES_CONTROLS){
            switch(row){
                case 0:toggle(text,"Free Movement: ",p->settings.features&ISLES_FREE_MOVEMENT);break;
                case 2:value(text,"Sensitivity: ",p->settings.sensitivity_milli);break;
                case 3:toggle(text,"Invert Vertical Look: ",p->settings.invert_y);break;
                case 4:value(text,"Vertical Look Limit: ",p->settings.pitch_limit);break;
                case 5:value(text,"Free Movement Speed: ",p->settings.speed_milli/1000);break;
                case 6:toggle(text,"Mouse In Menus: ",p->settings.features&ISLES_MENU_MOUSE);break;
                case 7:toggle(text,"Capture Cursor: ",p->settings.features&ISLES_CURSOR_CAPTURE);break;
            }
        }else if(m->page==ISLES_WORLD){
            switch(row){
                case 0:copy(text,"Flight Shortcut: ");append(text,m->binding==1?"Press A Key...":isles_shortcuts[p->settings.flight_key].name);break;
                case 1:copy(text,"Lighting Shortcut: ");append(text,m->binding==2?"Press A Key...":isles_shortcuts[p->settings.lighting_key].name);break;
                case 2:toggle(text,"Minimap Below World: ",p->settings.features&ISLES_MINIMAP_BELOW);break;
                case 3:{
                    char clock[6]={'0'+m->clock_hour/10,'0'+m->clock_hour%10,':','0'+m->clock_minute/10,'0'+m->clock_minute%10,0};
                    copy(text,"Time Of Day: ");append(text,clock);
                    if(m->clock_adjusted){int delta=(m->clock_hour-m->clock_base_hour+24)%24;char n[12];number(n,delta);append(text," (+");append(text,n);append(text,")");}
                    break;
                }
                case 4:copy(text,"Set Time Of Day");break;
            }
        }else if(m->page==ISLES_ASSISTANCE){
            switch(row){
                case 0:copy(text,"+1 HP");disabled=p->god_mode;break;
                case 1:copy(text,"+1 Stamina");disabled=p->god_mode;break;
                case 2:copy(text,"+1 Silver");disabled=p->god_mode;break;
                case 3:copy(text,"Cleanse Ailments");break;
                case 4:if(p->completed)toggle(text,"God Mode: ",p->god_mode);
                    else copy(text,"God Mode: Locked (Complete Any Ending)");
                    disabled=!p->completed;break;
                case 5:copy(text,"Movement Speed Penalty: 50%, +1 Min (Max 15)");disabled=1;break;
            }
        }else{
            if(row==0){copy(text,"Enemy: ");append(text,isles_enemy_name(m->enemy_type));}
            else if(row==1){copy(text,"Spawn Selected Enemy");disabled=!isles_can_spawn(p,m->enemy_type);}
            else if(row==2){copy(text,isles_can_spawn(p,m->enemy_type)?"Unlocked by a recorded defeat":"Defeat this type first to unlock it");disabled=1;}
        }
        if(text[0])paint.text(paint.context,isles_menu_row_x(m,row),isles_menu_row_y(m,row),text,row==m->row,disabled);
        if(paint.slider && m->page==ISLES_CONTROLS && (row==2 || row==4 || row==5))
            paint.slider(paint.context,isles_menu_row_x(m,row)+5,isles_menu_row_y(m,row)+15,180,row==2?p->settings.sensitivity_milli:row==4?p->settings.pitch_limit:p->settings.speed_milli,row==2?1:row==4?0:1000,row==2?2000:row==4?80:128000,row==m->row);
    }
}
void isles_hud_render(const IslesProfile *p,IslesPainter paint){
    char timer[6];if(!isles_timer(p,timer))return;
    paint.background(paint.context,560,244,80,34);
    paint.text(paint.context,580,253,timer,0,0);
}
