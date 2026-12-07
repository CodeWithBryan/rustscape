package core
import core.game.world.map.Location
import oracle.W
/** Adapter: HOME_LOCATION, nullable, from the case (a recorded read). */
class ServerConstants { companion object {
    @JvmStatic val HOME_LOCATION: Location? get() { W.emit("homeLocation"); return Location.of(W.state["home"]) }
} }
