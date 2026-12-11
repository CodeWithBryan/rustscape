package core.api

import core.game.node.entity.Entity

// The three ContentAPI functions NechryaelBehavior.kt calls: getAttribute and setAttribute are the
// original one-line bodies; animate records the call.
fun <T> getAttribute(entity: Entity, attribute: String, default: T): T {
    return entity.getAttribute(attribute, default)
}

fun <T> setAttribute(entity: Entity, attribute: String, value: T) {
    entity.setAttribute(attribute, value)
}

fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) {
    oracle.W.emit("animate", entity.key, anim, forced)
}
