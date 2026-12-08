// Recording shell of Skills: the original's skill constants (spliced) and the reads and write the listener makes,
// answered from the case: getStaticLevel ("staticLevel", the case's "levels"), getPrayerPoints ("prayerPoints", the
// case's "prayerPoints", a double recorded by its bits), setLevel ("setLevel").
package core.game.node.entity.skill;
public final class Skills {
 /* SKILL_CONSTANTS */
 public int getStaticLevel(int skill){oracle.W.emit("staticLevel",skill);return oracle.W.level(skill);}
 public double getPrayerPoints(){double v=oracle.W.points();oracle.W.emit("prayerPoints",oracle.W.bits(v));return v;}
 public void setLevel(int skill,int level){oracle.W.emit("setLevel",skill,level);}
}
