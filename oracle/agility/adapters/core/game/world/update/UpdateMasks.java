package core.game.world.update;
import core.game.node.entity.Entity;
import core.game.world.update.flag.EntityFlag;
// register is recorded with the flag and the context's fields.
public class UpdateMasks {
    private final Entity entity;
    public UpdateMasks(Entity entity) { this.entity = entity; }
    public boolean register(EntityFlag flag, Object context) {
        oracle.W.emit("register_mask", oracle.W.label(entity), flag.name(), oracle.W.context(context));
        return true;
    }
}
