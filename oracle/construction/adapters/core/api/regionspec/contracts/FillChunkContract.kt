package core.api.regionspec.contracts

import core.game.world.map.Region
import core.game.world.map.RegionChunk
import core.game.world.map.build.DynamicRegion

// Adapter: the fill contract's members HouseManager names.
open class FillChunkContract {
    open fun getChunk(x: Int, y: Int, plane: Int, dyn: DynamicRegion): RegionChunk? { throw oracle.W.unreached("getChunk") }
    open fun afterSetting(chunk: RegionChunk?, x: Int, y: Int, plane: Int, dyn: DynamicRegion) {}
    fun from(region: Region): FillChunkContract { throw oracle.W.unreached("from") }
    fun onPlanes(vararg planes: Int): FillChunkContract { throw oracle.W.unreached("onPlanes") }
    fun onCondition(fn: (Int, Int, Int) -> Boolean): FillChunkContract { throw oracle.W.unreached("onCondition") }
}
