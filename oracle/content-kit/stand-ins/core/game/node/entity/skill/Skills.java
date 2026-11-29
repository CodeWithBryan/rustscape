// Recording stand-in for Skills: the skill constants as the pinned source declares them, getLevel(skill) answered
// from the case's world (`skills`: skill index to level, default 1) and getMasteredSkills() from `mastered`
// (default 0). Not a port of Skills.
package core.game.node.entity.skill;
import oracle.Rec;
public final class Skills {
 /* ORIGINAL_LINE core/game/node/entity/skill/Skills.java :: public static final int ATTACK = 0, */
 final int oid;public Skills(int oid){this.oid=oid;}
 public int getLevel(int skill){Rec.emit("skillLevel",oid,skill);return oracle.Oracle.worldMapInt("skills",String.valueOf(skill),1);}
 public int getMasteredSkills(){Rec.emit("masteredSkills",oid);return oracle.Oracle.worldInt("mastered",0);}
}
