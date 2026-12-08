//! The region specification DSL (`core.api.regionspec`): RegionSpecification
//! with its region contracts (UseExistingRegionContract, EmptyRegionContract,
//! CloneRegionContract) and chunk contracts (FillChunkContract and its
//! `fillWith`, `from`, `onPlanes`, `onCondition`), over `dynamic_region`.
//!
//! A FillChunkContract is a [`FillChunk`] over a [`Fill`]: the condition,
//! the chunk (the delegate's chunk copied, or an override of `getChunk`) and
//! `afterSetting` are the Fill's; the planes and the source region are the
//! contract's. Checked by the construction house corpus
//! (fixtures/construction-house, docs/construction.md), which builds every
//! house through it.
use super::{
    chunk::{self, HandleChunk},
    dynamic_region::{self, Build, Error, Result},
    region,
    scene::{Assets, Services, World},
};

/// `RegionSpecContract.instantiateRegion()`.
pub enum RegionContract {
    /// `using(region)`: the region itself.
    Existing(region::Handle),
    /// EmptyRegionContract: an 8 by 8 chunk area reserved and an empty
    /// instance made over it (`new DynamicRegion(borders)`).
    Empty,
    /// `copyOf(regionId)`: `DynamicRegion.create(regionId)`.
    Clone(i32),
}

/// `ChunkSpecContract.populateChunks(dyn)`.
pub trait ChunkSpec<A: Assets, S: Services<A>, B: Build<A>> {
    fn populate_chunks(
        &mut self,
        world: &mut World<'_, A, S>,
        build: &mut B,
        dynamic: &region::Handle,
    ) -> Result<()>;
}

/// EmptyChunkContract.
pub struct EmptyChunk;
impl<A: Assets, S: Services<A>, B: Build<A>> ChunkSpec<A, S, B> for EmptyChunk {
    fn populate_chunks(
        &mut self,
        _: &mut World<'_, A, S>,
        _: &mut B,
        _: &region::Handle,
    ) -> Result<()> {
        Ok(())
    }
}

/// What a FillChunkContract (or a subclass) answers per destination chunk.
pub trait Fill<A: Assets, S: Services<A>, B: Build<A>> {
    /// `replaceCondition.invoke(x, y, plane)` (default: true).
    fn condition(&mut self, _x: usize, _y: usize, _plane: usize) -> Result<bool> {
        Ok(true)
    }
    /// `getChunk(x, y, plane, dyn)`: by default the delegate's chunk,
    /// copied (`?.copy()`); `None` skips the chunk.
    fn get_chunk(
        &mut self,
        world: &mut World<'_, A, S>,
        x: usize,
        y: usize,
        plane: usize,
        source: &region::Handle,
    ) -> Result<Option<HandleChunk>>;
    /// `afterSetting(chunk, x, y, plane, dyn)` (default: nothing).
    #[allow(clippy::too_many_arguments)]
    fn after_setting(
        &mut self,
        _world: &mut World<'_, A, S>,
        _build: &mut B,
        _chunk: &HandleChunk,
        _x: usize,
        _y: usize,
        _plane: usize,
        _dynamic: &region::Handle,
    ) -> Result<()> {
        Ok(())
    }
}

/// FillChunkContract: `planes` defaults to `[0]`; `source` is `from(region)`
/// (a contract used without one fails as the lateinit would).
pub struct FillChunk<F> {
    pub fill: F,
    pub source: Option<region::Handle>,
    pub planes: Vec<usize>,
}
impl<F> FillChunk<F> {
    pub fn new(fill: F) -> Self {
        Self {
            fill,
            source: None,
            planes: vec![0],
        }
    }
    /// `from(region)`.
    pub fn from(mut self, region: &region::Handle) -> Self {
        self.source = Some(region.clone());
        self
    }
    /// `onPlanes(planes...)`.
    pub fn on_planes(mut self, planes: &[usize]) -> Self {
        self.planes = planes.to_vec();
        self
    }
}
impl<A: Assets, S: Services<A>, B: Build<A>, F: Fill<A, S, B>> ChunkSpec<A, S, B> for FillChunk<F> {
    /// `populateChunks(dyn)`: per plane, x then y, every chunk the condition
    /// admits and `getChunk` gives is put in place with `replaceChunk` from
    /// the source region, then `afterSetting` runs.
    fn populate_chunks(
        &mut self,
        world: &mut World<'_, A, S>,
        build: &mut B,
        dynamic: &region::Handle,
    ) -> Result<()> {
        for &plane in &self.planes {
            for x in 0..dynamic_region::CHUNKS {
                for y in 0..dynamic_region::CHUNKS {
                    if !self.fill.condition(x, y, plane)? {
                        continue;
                    }
                    let source = self.source.clone().ok_or_else(|| {
                        Error::Binding("UninitializedPropertyAccessException: sourceRegion".into())
                    })?;
                    let Some(chunk) = self.fill.get_chunk(world, x, y, plane, &source)? else {
                        continue;
                    };
                    dynamic_region::replace_chunk(
                        world, build, dynamic, plane, x, y, &chunk, &source,
                    )?;
                    self.fill
                        .after_setting(world, build, &chunk, x, y, plane, dynamic)?;
                }
            }
        }
        Ok(())
    }
}

/// `fillWith(chunk)` / `fillWith(delegate)` with `onCondition(cond)`: the
/// delegate's chunk (given the destination and the source region) is copied
/// for each admitted destination.
pub struct With<D, C> {
    pub delegate: D,
    pub condition: C,
}
/// `fillWith(chunk)`: the same chunk everywhere, no condition.
#[allow(clippy::type_complexity)]
pub fn fill_with(
    chunk: Option<HandleChunk>,
) -> FillChunk<
    With<
        impl FnMut(usize, usize, usize, &region::Handle) -> Option<HandleChunk>,
        impl FnMut(usize, usize, usize) -> bool,
    >,
> {
    FillChunk::new(With {
        delegate: move |_, _, _, _: &region::Handle| chunk.clone(),
        condition: |_, _, _| true,
    })
}
impl<A, S, B, D, C> Fill<A, S, B> for With<D, C>
where
    A: Assets,
    S: Services<A>,
    B: Build<A>,
    D: FnMut(usize, usize, usize, &region::Handle) -> Option<HandleChunk>,
    C: FnMut(usize, usize, usize) -> bool,
{
    fn condition(&mut self, x: usize, y: usize, plane: usize) -> Result<bool> {
        Ok((self.condition)(x, y, plane))
    }
    fn get_chunk(
        &mut self,
        world: &mut World<'_, A, S>,
        x: usize,
        y: usize,
        plane: usize,
        source: &region::Handle,
    ) -> Result<Option<HandleChunk>> {
        match (self.delegate)(x, y, plane, source) {
            None => Ok(None),
            Some(chunk) => chunk::copy(world, &chunk)
                .map(Some)
                .map_err(|e| Error::Binding(format!("{e:?}"))),
        }
    }
}

/// `RegionSpecification(regionContract, chunkContracts...).build()`: the
/// region instantiated, `Region.load(dyn)` (with the region's own build
/// flag), then every chunk contract in order. Answers the region.
pub fn build<A: Assets, S: Services<A>, B: Build<A>>(
    world: &mut World<'_, A, S>,
    build: &mut B,
    region_contract: RegionContract,
    chunk_contracts: &mut [&mut dyn ChunkSpec<A, S, B>],
) -> Result<region::Handle> {
    let dynamic = match region_contract {
        RegionContract::Existing(region) => region,
        RegionContract::Empty => {
            let reserved = world.scene.reserved_areas.clone();
            let borders = dynamic_region::reserve_area(&reserved, 8, 8)?;
            // `new DynamicRegion(borders)` does not register (only
            // DynamicRegion.create does): the region is built unregistered.
            let region = dynamic_region::construct(
                world,
                -1,
                borders.south_west_x() >> 6,
                borders.south_west_y() >> 6,
            )?;
            dynamic_region::set_borders(&region, Some(borders))?;
            region
        }
        RegionContract::Clone(id) => dynamic_region::create(world, build, id)?,
    };
    region::load(world, &dynamic, None).map_err(Error::from)?;
    for contract in chunk_contracts.iter_mut() {
        contract.populate_chunks(world, build, &dynamic)?;
    }
    Ok(dynamic)
}
