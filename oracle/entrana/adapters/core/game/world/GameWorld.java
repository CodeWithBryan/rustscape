package core.game.world;
import oracle.W;
/** Adapter: the settings' skillcape perks flag, declared by the case. */
public final class GameWorld {
    public static final class Settings {
        public boolean getSkillcape_perks() { W.emit("skillcapePerks"); return W.flag("perks"); }
    }
    private static final Settings SETTINGS = new Settings();
    public static Settings getSettings() { return SETTINGS; }
}
