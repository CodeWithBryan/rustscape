   case"mapArea":{core.api.MapArea m=(core.api.MapArea)Class.forName((String)a.get("class")).getDeclaredConstructor().newInstance();String call=(String)a.get("call");
    if(call.equals("borders")){List<Object> out=new ArrayList<>();for(core.game.world.map.zone.ZoneBorders b:m.defineAreaBorders())out.add(Arrays.asList(b.southWestX,b.southWestY,b.northEastX,b.northEastY));return out;}
    core.game.node.entity.Entity e=(core.game.node.entity.Entity)Listen.node((List)a.get("node"));
    if(call.equals("enter")){m.areaEnter(e);return null;}
    if(call.equals("leave")){m.areaLeave(e,Boolean.TRUE.equals(a.get("logout")));return null;}
    throw new AssertionError("mapArea call "+call);}
