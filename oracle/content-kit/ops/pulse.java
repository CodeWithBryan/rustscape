case"pulse":{Object p=Class.forName("core.game.world.KitPulses").getMethod("get",int.class).invoke(null,Rec.n(a.get("i")));if(p==null)return "none";return ((core.game.system.task.Pulse)p).pulse();}
