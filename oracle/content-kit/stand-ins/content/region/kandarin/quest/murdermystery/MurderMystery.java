// Compile-only stand-in for MurderMystery's companion constant attributePoisonClue (MurderMystery.kt), which
// PoisonSalesman imports (`MurderMystery.Companion.attributePoisonClue`). Not a port of Murder Mystery: the quest
// class and its other members are not here. The value is the original's text; it is not a compile-time constant,
// so the class loads where it is read and the kit lists it only for the ports that read it.
package content.region.kandarin.quest.murdermystery;
public final class MurderMystery {
 public static final class Companion {
  public static final String attributePoisonClue = String.valueOf("/save:quest:murdermystery-poisonclue");
  private Companion() {}
 }
 private MurderMystery() {}
}
