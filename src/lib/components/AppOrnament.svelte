<script lang="ts">
  import { isIllustratedOrnament, type OrnamentStyle } from '../appearance';
  import OrnamentMotif from './OrnamentMotif.svelte';

  let { ornamentStyle = 'floral', intensity = 0.48, preview = false, placement = 'preview' }: {
    ornamentStyle: OrnamentStyle;
    intensity: number;
    preview?: boolean;
    placement?: 'preview' | 'sidebar' | 'header';
  } = $props();
  const corners = ['top-left', 'top-right', 'bottom-left', 'bottom-right'];
  const sides = ['left', 'right'];
  const illustrated = $derived(isIllustratedOrnament(ornamentStyle) ? ornamentStyle : null);
</script>

<div class="ornament-layer" class:illustrated data-ornament={ornamentStyle} class:preview={preview || placement === 'preview'} class:sidebar={placement === 'sidebar'} class:header={placement === 'header'} style={`--ornament-intensity:${intensity}`} aria-hidden="true">
  {#if illustrated}
    {#if placement === 'sidebar'}
      {#each sides as side (side)}
        <svg class={`illustrated-side ${side}`} viewBox="0 0 40 600" preserveAspectRatio="none" focusable="false">
          <path class="illustrated-stem" d="M9 4 C35 54 8 100 25 150S8 246 25 300 8 396 25 450 8 548 24 596" />
          {#each Array.from({ length: 7 }, (_, i) => i) as index (index)}
            <svg x={index % 2 ? 12 : 0} y={16 + index * 86} width="27" height="29" viewBox="0 0 96 72">
              <OrnamentMotif style={illustrated} />
            </svg>
          {/each}
        </svg>
      {/each}
    {:else}
      {#each corners as corner (corner)}
        <svg class={`ornament-corner illustrated-corner ${corner}`} viewBox="0 0 96 72" focusable="false">
          <OrnamentMotif style={illustrated} />
        </svg>
      {/each}
    {/if}
  {:else if placement === 'sidebar'}
    <svg class="sidebar-vine left" viewBox="0 0 42 700" preserveAspectRatio="none" focusable="false">
      <path class="side-stem" d="M7 0 C34 65 8 110 27 171 S5 277 26 348 S7 468 28 532 S8 640 20 700" />
      {#each Array.from({ length: 9 }, (_, index) => index) as bloom (bloom)}
        <g class="side-motif" transform={`translate(${bloom % 2 === 0 ? 9 : 25} ${30 + bloom * 78})`}>
          {#if ornamentStyle === 'floral'}
            <path d="M0 0 Q12 -12 19 -2 Q9 5 0 0 M1 3 Q-8 14 -16 8 Q-9 0 1 3" />
            <circle cx="0" cy="0" r="2.6" /><circle cx="0" cy="-5" r="2.1" /><circle cx="5" cy="0" r="2.1" /><circle cx="0" cy="5" r="2.1" /><circle cx="-5" cy="0" r="2.1" />
          {:else if ornamentStyle === 'celestial'}
            <path d="M-10 0 Q0 -12 10 0 Q0 12 -10 0 M0 -8v16 M-8 0h16" /><circle cx="0" cy="0" r="2" />
          {:else if ornamentStyle === 'lightning'}
            <path class="side-bolt" d="M2-12 -6 1 0 0 -3 12 8-3 2-2Z" />
          {:else if ornamentStyle === 'neon'}
            <path class="side-neon" d="M-10 0 Q0-12 10 0 Q0 12 -10 0 M-5 0Q0-6 5 0Q0 6-5 0" />
          {:else}
            <path d="M-7 0h14 M0-7v14" /><circle cx="0" cy="0" r="3" />
          {/if}
        </g>
      {/each}
    </svg>
    <svg class="sidebar-vine right" viewBox="0 0 42 700" preserveAspectRatio="none" focusable="false">
      <path class="side-stem" d="M7 0 C34 65 8 110 27 171 S5 277 26 348 S7 468 28 532 S8 640 20 700" />
      {#each Array.from({ length: 9 }, (_, index) => index) as bloom (bloom)}
        <g class="side-motif" transform={`translate(${bloom % 2 === 0 ? 9 : 25} ${30 + bloom * 78})`}>
          {#if ornamentStyle === 'floral'}
            <path d="M0 0 Q12 -12 19 -2 Q9 5 0 0 M1 3 Q-8 14 -16 8 Q-9 0 1 3" />
            <circle cx="0" cy="0" r="2.6" /><circle cx="0" cy="-5" r="2.1" /><circle cx="5" cy="0" r="2.1" /><circle cx="0" cy="5" r="2.1" /><circle cx="-5" cy="0" r="2.1" />
          {:else if ornamentStyle === 'celestial'}
            <path d="M-10 0 Q0 -12 10 0 Q0 12 -10 0 M0 -8v16 M-8 0h16" /><circle cx="0" cy="0" r="2" />
          {:else if ornamentStyle === 'lightning'}
            <path class="side-bolt" d="M2-12 -6 1 0 0 -3 12 8-3 2-2Z" />
          {:else if ornamentStyle === 'neon'}
            <path class="side-neon" d="M-10 0 Q0-12 10 0 Q0 12 -10 0 M-5 0Q0-6 5 0Q0 6-5 0" />
          {:else}
            <path d="M-7 0h14 M0-7v14" /><circle cx="0" cy="0" r="3" />
          {/if}
        </g>
      {/each}
    </svg>
  {/if}
  {#each illustrated ? [] : corners as corner (corner)}
    <svg class={`ornament-corner ${corner} ${ornamentStyle}`} viewBox="0 0 260 190" preserveAspectRatio="xMinYMin meet" focusable="false">
      {#if ornamentStyle === 'floral'}
        <path class="vine" d="M8 174 C42 143 17 113 66 91 C94 79 117 91 137 70 C157 49 149 25 181 15 C205 7 225 19 249 6" />
        <path class="leaf" d="M42 145 C25 139 18 126 20 115 C35 119 45 130 42 145 M77 97 C70 80 76 67 88 61 C94 75 90 89 77 97 M135 72 C123 57 124 43 133 34 C144 47 145 61 135 72 M196 13 C190 0 196 -7 207 -13 C214 0 208 10 196 13" />
        <g class="horn"><path d="M27 151 C18 130 26 106 48 90 C69 75 73 58 64 46 C56 36 41 38 36 48 C30 61 45 70 52 61 C57 55 50 49 47 54"/><path d="M28 135 C40 132 48 123 53 111 M37 116 C49 113 59 103 63 91 M49 96 C60 92 67 82 70 72 M56 76 C68 69 73 58 70 49"/></g>
        <g class="blossom"><circle cx="109" cy="112" r="8"/><circle cx="109" cy="98" r="7"/><circle cx="122" cy="105" r="7"/><circle cx="117" cy="119" r="7"/><circle cx="101" cy="120" r="7"/><circle cx="96" cy="106" r="7"/><circle class="center" cx="109" cy="110" r="4"/></g>
        <g class="blossom second"><circle cx="205" cy="53" r="6"/><circle cx="205" cy="42" r="5"/><circle cx="215" cy="48" r="5"/><circle cx="211" cy="59" r="5"/><circle cx="199" cy="59" r="5"/><circle cx="195" cy="48" r="5"/><circle class="center" cx="205" cy="52" r="3"/></g>
        <path class="heart" d="M165 112 C151 101 143 91 151 84 C158 78 165 83 168 89 C174 82 184 80 188 89 C193 99 179 107 165 112Z"/>
        <g class="paw"><ellipse cx="225" cy="130" rx="8" ry="6"/><circle cx="215" cy="119" r="3.5"/><circle cx="224" cy="115" r="3.5"/><circle cx="233" cy="119" r="3.5"/></g>
        <path class="sparkle" d="M96 48 v15 m-8 -8 h16 M239 83 v11 m-6 -5 h12 M145 148 v9 m-5 -4 h10"/>
      {:else if ornamentStyle === 'celestial'}
        <path class="orbit" d="M7 175 C63 124 27 68 92 50 C151 34 158 78 211 49 C231 38 242 20 254 5 M9 184 C66 136 39 93 88 73 C131 55 155 101 208 74 C227 64 244 42 258 29"/>
        <path class="moon" d="M53 36 A25 25 0 1 0 78 72 A20 20 0 1 1 53 36Z"/>
        <path class="constellation" d="M104 93 L128 71 L151 88 L173 61 L197 67 M128 71 l-2 -7 M151 88 l7 10 M173 61 l-2 -10"/><circle class="star" cx="104" cy="93" r="4"/><circle class="star" cx="128" cy="71" r="4"/><circle class="star" cx="151" cy="88" r="4"/><circle class="star" cx="173" cy="61" r="4"/><circle class="star" cx="197" cy="67" r="4"/>
        <path class="heart-star" d="M110 139 C101 132 96 126 101 121 C106 116 111 121 113 124 C116 120 122 117 126 122 C130 128 120 135 110 139Z"/>
        <path class="sparkle" d="M214 111 v22 m-11 -11 h22 M84 130 v14 m-7 -7 h14 M238 87 v12 m-6 -6 h12"/>
      {:else if ornamentStyle === 'lightning'}
        <path class="cloud" d="M28 65 C14 65 10 55 15 46 C18 39 25 37 31 39 C35 24 48 20 58 28 C67 14 89 18 92 34 C106 32 112 44 107 54 C104 62 97 64 87 64Z M23 70 C36 77 46 77 54 69 M62 71 C71 78 84 77 93 69"/>
        <path class="bolt" d="M89 76 Q97 68 104 76 L95 101 Q93 106 100 103 L120 92 Q128 89 125 98 L110 134 Q108 139 101 137 L89 132 Q83 130 85 124 L91 110 Q93 106 87 108 L71 117 Q65 121 66 113Z"/>
        <path class="curl" d="M8 174 C41 143 42 122 63 104 C79 90 95 91 108 81 M115 145 C139 124 139 100 155 91"/>
        <path class="heart" d="M170 65 C160 58 154 51 159 46 C164 41 170 45 172 49 C176 44 183 42 187 47 C192 54 181 61 170 65Z"/>
        <path class="sparkle" d="M209 96 v20 m-10 -10 h20 M227 35 v16 m-8 -8 h16 M145 46 v12 m-6 -6 h12"/>
      {:else if ornamentStyle === 'neon'}
        <path class="tube" d="M13 171 C40 147 24 115 58 93 C81 78 106 81 124 62 C144 41 135 21 162 14 C181 9 193 17 207 7"/>
        <path class="tube inner" d="M27 168 C51 143 38 119 67 101 C88 88 111 89 132 68 C153 46 145 31 165 25 C179 21 187 26 199 20"/>
        <path class="spiral" d="M47 120 C35 105 42 86 57 78 C73 70 87 81 82 94 C78 105 62 103 62 93 C62 87 69 86 72 90"/>
        <path class="heart" d="M157 125 C145 116 138 108 144 102 C150 96 157 101 159 105 C164 99 172 98 176 104 C181 111 169 120 157 125Z"/>
        <path class="sparkle" d="M218 58 v20 m-10 -10 h20 M101 43 v14 m-7 -7 h14 M224 134 v12 m-6 -6 h12"/>
        <circle class="node" cx="207" cy="20" r="5"/><circle class="node" cx="24" cy="169" r="5"/>
      {:else}
        <path class="minimal-vine" d="M11 177 C47 144 19 103 66 78 C105 57 143 75 162 46 C180 19 207 27 249 7"/>
        <path class="minimal-horn" d="M31 148 C20 122 34 98 55 84 C70 74 74 57 65 48 C57 40 44 43 42 52 C40 60 49 64 53 58"/><path class="minimal-ridge" d="M31 130 Q48 124 57 106 M41 106 Q58 100 65 83 M55 86 Q70 78 72 60"/>
        <path class="minimal-heart" d="M156 85 C147 78 143 72 148 68 C153 64 158 68 160 71 C164 66 171 65 174 70 C178 76 167 82 156 85Z"/>
        <circle class="minimal-flower" cx="104" cy="111" r="8"/><circle class="minimal-flower" cx="104" cy="111" r="3"/>
      {/if}
    </svg>
  {/each}
</div>

<style>
  .ornament-layer { position: absolute; z-index: 0; inset: 0; overflow: hidden; pointer-events: none; opacity: var(--ornament-intensity, .48); color: var(--color-accent-primary); color: color-mix(in srgb, var(--color-accent-primary) 65%, #a987bf); }
  .ornament-corner { position: absolute; width: clamp(190px, 19vw, 270px); height: auto; overflow: visible; fill: none; stroke: currentColor; stroke-width: 2.5; stroke-linecap: round; stroke-linejoin: round; }
  .top-left { top: 4px; left: 4px; }
  .top-right { top: 4px; right: 4px; transform: scaleX(-1); }
  .bottom-left { bottom: 4px; left: 4px; transform: scaleY(-1); }
  .bottom-right { bottom: 4px; right: 4px; transform: scale(-1); }
  .floral .vine,.celestial .orbit,.minimal .minimal-vine { stroke: color-mix(in srgb, currentColor 78%, #d3a4bd); stroke-width: 3.2; }
  .floral .horn { stroke: color-mix(in srgb, currentColor 70%, #eadfc5); stroke-width: 4; }
  .floral .leaf { fill: color-mix(in srgb, var(--color-surface-primary) 25%, #b4c5a6); stroke: color-mix(in srgb, currentColor 75%, #9cb790); }
  .blossom { fill: color-mix(in srgb, var(--color-surface-primary) 60%, #d99dbb); stroke: color-mix(in srgb, currentColor 65%, #bd759b); stroke-width: 1.7; }
  .blossom .center { fill: #f1d9a4; stroke: #b78a59; stroke-width: 1.4; }
  .blossom.second { fill: color-mix(in srgb, var(--color-surface-primary) 60%, #eee1b9); }
  .heart,.heart-star,.minimal-heart { fill: color-mix(in srgb, var(--color-surface-primary) 30%, #de9eb4); stroke: color-mix(in srgb, currentColor 80%, #c778a0); stroke-width: 2; }
  .paw { fill: color-mix(in srgb, var(--color-surface-primary) 45%, #c3addc); stroke: color-mix(in srgb, currentColor 60%, #a28cbd); stroke-width: 1.5; }
  .sparkle { stroke: color-mix(in srgb, currentColor 55%, #f0d998); stroke-width: 2.5; }
  .celestial .orbit { stroke-width: 2; stroke-dasharray: 7 8; opacity: .8; }
  .celestial .moon { fill: color-mix(in srgb, var(--color-surface-primary) 30%, #e6d7a4); stroke: color-mix(in srgb, currentColor 70%, #d9c98f); stroke-width: 2.6; }
  .constellation { stroke-width: 1.8; stroke-dasharray: 4 5; }
  .star { fill: #f0d998; stroke: #c4a86d; stroke-width: 1; }
  .lightning .cloud,.lightning .curl { stroke: color-mix(in srgb, currentColor 72%, #c6b5d8); stroke-width: 3; }
  .lightning .bolt { fill: color-mix(in srgb, var(--color-surface-primary) 15%, #e8bd72); stroke: color-mix(in srgb, currentColor 70%, #dfad62); stroke-width: 3; }
  .neon .tube,.neon .spiral { stroke: #5af4ee; stroke-width: 5; filter: drop-shadow(0 0 4px #5af4ee) drop-shadow(0 0 9px #df51cf80); }
  .neon .inner { stroke: #f4a7e7; stroke-width: 1.8; filter: none; }
  .neon .node { fill: #fff3ff; stroke: #59f3ed; stroke-width: 3; filter: drop-shadow(0 0 5px #5af4ee); }
  .minimal .minimal-vine { stroke-width: 2.5; }
  .minimal .minimal-horn { stroke: color-mix(in srgb, currentColor 70%, #e8d9bd); stroke-width: 3; }
  .minimal .minimal-ridge { stroke-width: 1.3; }
  .minimal-flower { fill: color-mix(in srgb, var(--color-surface-primary) 35%, #d9a6bb); stroke: currentColor; stroke-width: 1.6; }
  .ornament-layer.preview .ornament-corner { width: clamp(72px, 18%, 112px); }
  .ornament-layer.preview .top-left,.ornament-layer.preview .top-right { top: 3px; }
  .ornament-layer.preview .bottom-left,.ornament-layer.preview .bottom-right { bottom: 3px; }
  .ornament-layer.sidebar { position: absolute; inset: 0; height: 100%; opacity: calc(var(--ornament-intensity, .48) * .58); }
  .ornament-layer.sidebar .ornament-corner { display:none; }
  .sidebar-vine { position:absolute; top:1.5%; bottom:1.5%; width:48px; height:97%; overflow:visible; fill:none; stroke:currentColor; stroke:color-mix(in srgb,currentColor 74%,#d6c298); stroke-width:1.2; stroke-linecap:round; stroke-linejoin:round; }
  .sidebar-vine.left { left:1px; }
  .sidebar-vine.right { right:1px; transform:scaleX(-1); }
  .side-stem { stroke-width:1.5; }
  .side-motif { fill:color-mix(in srgb,var(--color-surface-primary) 30%,#ddb1c0); stroke:color-mix(in srgb,currentColor 72%,#bb829b); stroke-width:1; }
  .side-bolt { fill:color-mix(in srgb,var(--color-surface-primary) 15%,#e8bd72); }
  .side-neon { fill:none; stroke:#5af4ee; stroke-width:1.8; filter:drop-shadow(0 0 3px #5af4ee) drop-shadow(0 0 6px #df51cf80); }
  .ornament-layer.header { position: absolute; inset: 0 auto auto 0; width: min(260px, 42%); height: 76px; }
  .ornament-layer.header .ornament-corner { width: 112px; }
  .ornament-layer.header .top-left,.ornament-layer.header .top-right { top: -32px; }
  .ornament-layer.header .bottom-left,.ornament-layer.header .bottom-right { display: none; }
  @media (max-width: 760px) { .ornament-layer.sidebar { display:none; } .ornament-layer.header { height: 54px; width: 105px; } .ornament-layer.header .ornament-corner { width: 76px; } }
  .illustrated { color: var(--accent-text); }
  .illustrated .illustrated-corner { transform: none; width: clamp(58px, 15%, 108px); }
  .illustrated.header .illustrated-corner { top: 5px; width: 82px; }
  .illustrated-side { position: absolute; top: 2%; height: 96%; width: 39px; }
  .illustrated-side.left { left: 1px; }
  .illustrated-side.right { right: 1px; }
  .illustrated-stem { stroke: currentColor; stroke-width: 1.5; stroke-opacity: .45; fill: none; }
  @media (max-width: 760px) {
    .illustrated.header .illustrated-corner { width: 64px; }
    .illustrated.header .top-right { display: none; }
  }
  @media (prefers-reduced-motion: reduce) { .ornament-layer, .ornament-layer * { animation: none !important; transition: none !important; } }
</style>
