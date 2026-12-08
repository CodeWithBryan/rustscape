// Stand-in for HousingStyle: the pinned constants (their window Decoration kept as a name), hasLevel with the
// original body, and the getters of the level and cost.
package content.global.skill.construction;
import core.game.node.entity.player.Player;import core.game.node.entity.skill.Skills;
public enum HousingStyle {
 /* ORIGINAL_LINE content/global/skill/construction/HousingStyle.java :: BASIC_WOOD  */
 /* ORIGINAL_LINE content/global/skill/construction/HousingStyle.java :: BASIC_STONE  */
 /* ORIGINAL_LINE content/global/skill/construction/HousingStyle.java :: WHITEWASHED_STONE  */
 /* ORIGINAL_LINE content/global/skill/construction/HousingStyle.java :: FREMENNIK_STYLE_WOOD( */
 /* ORIGINAL_LINE content/global/skill/construction/HousingStyle.java :: TROPICAL_WOOD  */
 /* ORIGINAL_LINE content/global/skill/construction/HousingStyle.java :: FANCY_STONE  */
 private static final class Decoration { static final String BASIC_WOOD_WINDOW="BASIC_WOOD_WINDOW",BASIC_STONE_WINDOW="BASIC_STONE_WINDOW",WHITEWASHED_STONE_WINDOW="WHITEWASHED_STONE_WINDOW",FREMENNIK_WINDOW="FREMENNIK_WINDOW",TROPICAL_WOOD_WINDOW="TROPICAL_WOOD_WINDOW",FANCY_STONE_WINDOW="FANCY_STONE_WINDOW"; }
 private final int levelRequirement;private final int cost;
 HousingStyle(int level,int cost,int regionId,int plane,int doorId,int secondDoorId,int wallId,int secondWallId,String window){this.levelRequirement=level;this.cost=cost;}
 HousingStyle(int level,int cost,int regionId,int plane,int doorId,int secondDoorId,int wallId,String window){this.levelRequirement=level;this.cost=cost;}
 /* ORIGINAL_METHOD content/global/skill/construction/HousingStyle.java :: public boolean hasLevel(Player player) */
 public int getLevel(){return levelRequirement;}
 public int getCost(){return cost;}
}
