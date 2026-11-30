// Recording stand-in for the Skills a content port reads: the original's skill constants (compile-time constants,
// inlined by javac as against the original) and getStaticLevel, recorded as "staticLevel" and answered from the
// case's "levels" (skill index -> level; 1 when absent). Not a port of Skills.
package core.game.node.entity.skill;
import oracle.Rec;
public class Skills {
 public static final int ATTACK=0,DEFENCE=1,STRENGTH=2,HITPOINTS=3,RANGE=4,PRAYER=5,MAGIC=6;
 public int getStaticLevel(int skill){Rec.emit("staticLevel",skill);Object v=oracle.Oracle.mapValue("levels",String.valueOf(skill));return v==null?1:Rec.n(v);}
}
