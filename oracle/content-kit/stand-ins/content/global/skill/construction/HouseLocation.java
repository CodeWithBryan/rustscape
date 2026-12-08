// Stand-in for HouseLocation: the pinned constants (their exit Location kept as plain coordinates), hasLevel and
// getName with the original bodies (formatDisplayName inserted from the pinned StringUtils), and the getters.
package content.global.skill.construction;
import core.game.node.entity.player.Player;import core.game.node.entity.skill.Skills;
public enum HouseLocation {
 /* ORIGINAL_LINE content/global/skill/construction/HouseLocation.java :: NOWHERE( */
 /* ORIGINAL_LINE content/global/skill/construction/HouseLocation.java :: RIMMINGTON( */
 /* ORIGINAL_LINE content/global/skill/construction/HouseLocation.java :: TAVERLY( */
 /* ORIGINAL_LINE content/global/skill/construction/HouseLocation.java :: POLLNIVNEACH( */
 /* ORIGINAL_LINE content/global/skill/construction/HouseLocation.java :: RELLEKKA( */
 /* ORIGINAL_LINE content/global/skill/construction/HouseLocation.java :: BRIMHAVEN( */
 /* ORIGINAL_LINE content/global/skill/construction/HouseLocation.java :: YANILLE( */
 private static final class Location { static int[] create(int x,int y,int z){return new int[]{x,y,z};} }
 private static final class StringUtils {
  /* ORIGINAL_METHOD core/tools/StringUtils.java :: public static String formatDisplayName(String name) */
 }
 private final int portalId;private final int[] exitLocation;private final int cost;private final int levelRequirement;
 HouseLocation(int portalId,int[] exitLocation,int cost,int levelRequirement){this.portalId=portalId;this.exitLocation=exitLocation;this.cost=cost;this.levelRequirement=levelRequirement;}
 /* ORIGINAL_METHOD content/global/skill/construction/HouseLocation.java :: public boolean hasLevel(Player player) */
 /* ORIGINAL_METHOD content/global/skill/construction/HouseLocation.java :: public String getName() */
 public int getPortalId(){return portalId;}
 public int getCost(){return cost;}
 public int getLevelRequirement(){return levelRequirement;}
}
