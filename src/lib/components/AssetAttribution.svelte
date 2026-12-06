<script lang="ts">
  import { isProductionAsset, type AssetRecord } from '../assets';

  let { asset }: { asset: AssetRecord } = $props();

  let productionAsset = $derived(isProductionAsset(asset) ? asset : null);
  let primaryCreator = $derived.by(() => {
    if (!productionAsset) return null;
    const role = productionAsset.category.toLowerCase().includes('photo') ? 'photographer' : 'artist';
    return productionAsset.contributors.find((contributor) => contributor.role === role) ?? null;
  });
</script>

{#if productionAsset && primaryCreator}
  <figure class="credited-asset">
    <img src={productionAsset.localAssetPath} alt={productionAsset.title} loading="lazy" />
    <a class="image-credit" href={primaryCreator.profileUrl} target="_blank" rel="noreferrer">{productionAsset.visibleCredit}</a>
    <figcaption>
      <details>
        <summary>Attribution and licensing details</summary>
        <p>Artwork: {productionAsset.title}</p>
        <p>Required visible credit: {productionAsset.visibleCredit}</p>
        <p>Source platform: {productionAsset.platform}</p>
        <p>License: {productionAsset.license.name} ({productionAsset.license.status.replaceAll('_', ' ')})</p>
        <p>Permission status: {productionAsset.permissionStatus}</p>
        <ul aria-label="Image contributors">
          {#each productionAsset.contributors as contributor}
            <li>
              <span>{contributor.role.replaceAll('_', ' ')}:</span>
              <a href={contributor.profileUrl} target="_blank" rel="noreferrer">{contributor.handle ?? contributor.publicName}</a>
              {#if contributor.platform}<span> · {contributor.platform}</span>{/if}
            </li>
          {/each}
        </ul>
        <a class="original-source" href={productionAsset.originalPublicationUrl} target="_blank" rel="noreferrer">View original publication</a>
      </details>
    </figcaption>
  </figure>
{:else}
  <p class="asset-unavailable" role="status">This image is not approved for production display.</p>
{/if}

<style>
  .credited-asset { position: relative; margin: 0; }
  img { display: block; max-width: 100%; height: auto; }
  .image-credit {
    position: absolute;
    inset-block-end: 0.5rem;
    inset-inline-start: 0.5rem;
    z-index: 1;
    max-width: calc(100% - 1rem);
    padding: 0.25rem 0.45rem;
    border-radius: 0.2rem;
    background: rgb(0 0 0 / 68%);
    color: #fff;
    font-size: clamp(0.675rem, 1.5vw, 0.875rem);
    line-height: 1.25;
    overflow-wrap: anywhere;
    text-decoration: underline;
    text-underline-offset: 0.12em;
  }
  .image-credit:focus-visible { outline: 2px solid #fff; outline-offset: 2px; }
  figcaption { padding-block: 0.6rem; font-size: 0.875rem; }
  ul { margin: 0 0 0.35rem; padding: 0; list-style: none; }
  .original-source { display: inline-block; }
  .asset-unavailable { margin: 0; }
</style>
