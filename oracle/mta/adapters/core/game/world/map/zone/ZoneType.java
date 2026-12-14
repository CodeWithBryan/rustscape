package core.game.world.map.zone;
public enum ZoneType { DEFAULT(0), SAFE(1); private final int id; ZoneType(int id) { this.id = id; } public int getId() { return id; } }
