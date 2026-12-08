export type AssetRole =
  | 'artist'
  | 'photographer'
  | 'subject_model'
  | 'performer'
  | 'character_owner'
  | 'fursuit_maker'
  | 'editor'
  | 'colorist'
  | 'designer'
  | 'writer'
  | 'publisher'
  | 'rights_holder'
  | 'other';

export interface AssetContributor {
  role: AssetRole;
  publicName: string | null;
  handle: string | null;
  platform: string | null;
  profileUrl: string | null;
  identityStatus: 'verified_from_primary_source' | 'unverified' | 'unknown';
  notes: string;
}

export interface AssetLicense {
  status:
    | 'unknown'
    | 'copyrighted_permission_required'
    | 'permission_requested'
    | 'license_granted'
    | 'permission_granted'
    | 'public_domain_verified'
    | 'prohibited';
  name: string;
  url: string | null;
  commercialRedistribution: boolean | null;
  authorizedUses?: Array<'in_app_display' | 'public_github_repository' | 'application_releases'>;
  allowedModifications: string[];
  proofReference: string | null;
}

export interface AssetRecord {
  id: string;
  title: string;
  category: string;
  description: string;
  contributors: AssetContributor[];
  originalPublicationUrl: string | null;
  discoverySourceUrl: string;
  creatorProfileUrl: string | null;
  platform: string;
  publishedDate: string | null;
  sfwStatus: 'reviewed_sfw' | 'reviewed_not_sfw' | 'unreviewed';
  humanAuthorshipStatus?: 'verified_from_primary_source' | 'unverified' | 'unknown';
  license: AssetLicense;
  permissionStatus: 'discovery_only' | 'permission_required' | 'approved' | 'prohibited';
  productionStatus: 'reference_only' | 'in_review' | 'approved' | 'rejected';
  productionEligible?: boolean;
  depictedPartyConsent?: 'documented' | 'not_applicable' | 'unknown' | 'declined';
  potentialUses: string[];
  recommendedNextAction: string;
  localAssetPath: string | null;
  visibleCredit: string | null;
}

export type ProductionAsset = AssetRecord & {
  productionEligible: true;
  originalPublicationUrl: string;
  localAssetPath: string;
  visibleCredit: string;
  license: AssetLicense & {
    authorizedUses: Array<'in_app_display' | 'public_github_repository' | 'application_releases'>;
    proofReference: string;
  };
  humanAuthorshipStatus: 'verified_from_primary_source';
  depictedPartyConsent: 'documented' | 'not_applicable';
  contributors: Array<AssetContributor & { profileUrl: string; identityStatus: 'verified_from_primary_source' }>;
};

const allowedRoles = new Set<AssetRole>([
  'artist', 'photographer', 'subject_model', 'performer', 'character_owner', 'fursuit_maker',
  'editor', 'colorist', 'designer', 'writer', 'publisher', 'rights_holder', 'other',
]);

export function isProductionAsset(value: unknown): value is ProductionAsset {
  if (!value || typeof value !== 'object') return false;
  const asset = value as Partial<AssetRecord>;
  if (
    asset.productionStatus !== 'approved'
    || asset.productionEligible !== true
    || asset.permissionStatus !== 'approved'
    || asset.sfwStatus !== 'reviewed_sfw'
    || asset.humanAuthorshipStatus !== 'verified_from_primary_source'
    || !['documented', 'not_applicable'].includes(asset.depictedPartyConsent ?? '')
    || !asset.localAssetPath
    || /^(?:\/\/|[a-z][a-z0-9+.-]*:)/i.test(asset.localAssetPath)
    || !asset.visibleCredit?.trim()
    || !isWebUrl(asset.originalPublicationUrl)
    || !Array.isArray(asset.contributors)
    || asset.contributors.length === 0
  ) return false;

  const isPhotograph = (asset.category?.toLowerCase().includes('photo') ?? false)
    || asset.contributors.some((contributor) => contributor.role === 'photographer');
  const primaryCreatorRole: AssetRole = isPhotograph ? 'photographer' : 'artist';
  const primaryCreator = asset.contributors.find((contributor) => contributor.role === primaryCreatorRole);
  const primaryCreditNames = new Set(
    [primaryCreator?.publicName, primaryCreator?.handle]
      .map((name) => name?.trim())
      .filter((name): name is string => Boolean(name)),
  );
  const visibleCredit = asset.visibleCredit;
  if (
    !primaryCreator
    || primaryCreator.identityStatus !== 'verified_from_primary_source'
    || !isWebUrl(primaryCreator.profileUrl)
    || !visibleCredit
    || ![...primaryCreditNames].some((name) => visibleCredit === `Credits to: ${name}`)
  ) return false;

  const license = asset.license;
  if (
    !license
    || !['license_granted', 'permission_granted', 'public_domain_verified'].includes(license.status)
    || !license.proofReference?.trim()
    || !license.authorizedUses?.includes('in_app_display')
    || !license.authorizedUses?.includes('public_github_repository')
    || !license.authorizedUses?.includes('application_releases')
  ) return false;

  return asset.contributors.every((contributor) =>
    allowedRoles.has(contributor.role)
    && contributor.identityStatus === 'verified_from_primary_source'
    && Boolean(contributor.publicName?.trim() || contributor.handle?.trim())
    && isWebUrl(contributor.profileUrl)
  );
}

function isWebUrl(value: string | null | undefined): value is string {
  return Boolean(value && /^https?:\/\/[^\s]+$/i.test(value));
}
