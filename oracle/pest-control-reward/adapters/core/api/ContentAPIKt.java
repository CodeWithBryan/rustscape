package core.api;

import core.game.node.entity.Entity;

/** Adapter: getStatLevel as ContentAPI.kt writes it (entity.skills.getStaticLevel(skill)). */
public final class ContentAPIKt {
    public static int getStatLevel(Entity entity, int skill) { return entity.getSkills().getStaticLevel(skill); }
}
