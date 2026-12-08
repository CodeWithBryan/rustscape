package core.api.regionspec

import core.api.regionspec.contracts.FillChunkContract
import core.game.world.map.Region
import core.game.world.map.RegionChunk
import core.game.world.map.build.DynamicRegion

// Adapter: the region specification HouseManager builds; this corpus builds no instance.
class RegionSpecification(vararg contracts: Any) { fun build() { throw oracle.W.unreached("RegionSpecification.build") } }
class TargetContract
fun using(region: DynamicRegion): TargetContract { throw oracle.W.unreached("using") }
fun fillWith(chunk: RegionChunk?): FillChunkContract { throw oracle.W.unreached("fillWith") }
fun fillWith(fn: (Int, Int, Int, Region) -> RegionChunk?): FillChunkContract { throw oracle.W.unreached("fillWith") }
