   case"iface":{Class<?> k=Class.forName("core.game.interaction.InterfaceListeners");String call=(String)a.get("call");Class<?> pl=core.game.node.entity.player.Player.class,co=core.game.component.Component.class;
    try{if(call.equals("define")){Object l=Class.forName((String)a.get("class")).getDeclaredConstructor().newInstance();l.getClass().getMethod("defineInterfaceListeners").invoke(l);return null;}
     core.game.component.Component c=new core.game.component.Component(Rec.n(a.get("component")));
     if(call.equals("open"))return k.getMethod("runOpen",pl,co).invoke(null,player,c);
     if(call.equals("close"))return k.getMethod("runClose",pl,co).invoke(null,player,c);
     if(call.equals("button"))return k.getMethod("run",pl,co,int.class,int.class,int.class,int.class).invoke(null,player,c,Rec.n(a.get("opcode")),Rec.n(a.get("button")),Rec.n(a.get("slot")),Rec.n(a.get("item")));
    }catch(java.lang.reflect.InvocationTargetException e){throw e.getCause();}
    throw new AssertionError("iface call "+call);}
