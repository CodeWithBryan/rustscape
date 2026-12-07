package core.game.event;
import core.game.node.entity.Entity;
/** Adapter: the hook interface. */
public interface EventHook<T> { void process(Entity entity, T event); }
