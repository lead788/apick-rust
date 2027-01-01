// 자동 생성 파일입니다. tools/generate.js 로 다시 만드세요. 직접 고치지 마세요.
use crate::{BodyKind, Method, OutputKind, ServiceDef};

pub static BUSINESS_DETAILS: ServiceDef = ServiceDef { name: "businessDetails", endpoint: "/rest/biz_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 50000, filename: None };
pub static VENTURE_BUSINESS: ServiceDef = ServiceDef { name: "ventureBusiness", endpoint: "/rest/venture_biz_info", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 50000, filename: None };
pub static ECOMMERCE_REGISTRATION: ServiceDef = ServiceDef { name: "ecommerceRegistration", endpoint: "/rest/ecommerce_registration", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 25000, filename: None };
pub static TRACK_PARCEL: ServiceDef = ServiceDef { name: "trackParcel", endpoint: "/rest/parcel_tracking", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static TRACK_PARCEL_AUTO: ServiceDef = ServiceDef { name: "trackParcelAuto", endpoint: "/rest/parcel_tracking_auto", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static VALIDATE_EMAIL: ServiceDef = ServiceDef { name: "validateEmail", endpoint: "/rest/check_email_valid", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 20000, filename: None };
pub static VALIDATE_PHONE: ServiceDef = ServiceDef { name: "validatePhone", endpoint: "/rest/check_phone_valid", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 20000, filename: None };
pub static HOLIDAYS: ServiceDef = ServiceDef { name: "holidays", endpoint: "/rest/holiday_info", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static SEARCH_ADDRESS: ServiceDef = ServiceDef { name: "searchAddress", endpoint: "/rest/search_juso", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 20000, filename: None };
pub static VEHICLE_MODEL_INFO: ServiceDef = ServiceDef { name: "vehicleModelInfo", endpoint: "/rest/vehicle_model_info", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 20000, filename: None };
pub static VEHICLE_CATALOG: ServiceDef = ServiceDef { name: "vehicleCatalog", endpoint: "/rest/vehicle_catalog", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 20000, filename: None };
pub static OCR: ServiceDef = ServiceDef { name: "ocr", endpoint: "/rest/ocr", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static READ_BUSINESS_DOCUMENT: ServiceDef = ServiceDef { name: "readBusinessDocument", endpoint: "/rest/business_doc_ocr", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static FACE_SIMILARITY: ServiceDef = ServiceDef { name: "faceSimilarity", endpoint: "/rest/face_similarity", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 65000, filename: None };
pub static MASK_RESIDENT_NUMBER: ServiceDef = ServiceDef { name: "maskResidentNumber", endpoint: "/rest/hide_rrn", method: Method::Post, body: BodyKind::Form, output: OutputKind::Binary, timeout_ms: 35000, filename: Some("masked.png") };
pub static MASK_RESIDENCE_CARD: ServiceDef = ServiceDef { name: "maskResidenceCard", endpoint: "/rest/identity_document_residence_card", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static MASK_PASSPORT: ServiceDef = ServiceDef { name: "maskPassport", endpoint: "/rest/identity_document_passport", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static MASK_ID_CARD: ServiceDef = ServiceDef { name: "maskIdCard", endpoint: "/rest/identity_document_id_card", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static MASK_DRIVER_LICENSE: ServiceDef = ServiceDef { name: "maskDriverLicense", endpoint: "/rest/identity_document_driver_license", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static DNS_LOOKUP: ServiceDef = ServiceDef { name: "dnsLookup", endpoint: "/rest/nslookup", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 16000, filename: None };
pub static GEOLOCATE: ServiceDef = ServiceDef { name: "geolocate", endpoint: "/rest/location", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static WHOIS: ServiceDef = ServiceDef { name: "whois", endpoint: "/rest/whois", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GOOGLE_SEARCH: ServiceDef = ServiceDef { name: "googleSearch", endpoint: "/rest/google_search", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 50000, filename: None };
pub static GOOGLE_IMAGE_SEARCH: ServiceDef = ServiceDef { name: "googleImageSearch", endpoint: "/rest/google_image_search", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 50000, filename: None };
pub static GOOGLE_NEWS_SEARCH: ServiceDef = ServiceDef { name: "googleNewsSearch", endpoint: "/rest/google_news_search", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 50000, filename: None };
pub static GOOGLE_SHOPPING_SEARCH: ServiceDef = ServiceDef { name: "googleShoppingSearch", endpoint: "/rest/google_shopping_search", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 50000, filename: None };
pub static GOOGLE_MAPS_SEARCH: ServiceDef = ServiceDef { name: "googleMapsSearch", endpoint: "/rest/google_maps_search", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 100000, filename: None };
pub static GOOGLE_RANK_CHECK: ServiceDef = ServiceDef { name: "googleRankCheck", endpoint: "/rest/google_rank_check", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 50000, filename: None };
pub static INSTAGRAM_PROFILE: ServiceDef = ServiceDef { name: "instagramProfile", endpoint: "/rest/instagram_profile", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 110000, filename: None };
pub static INSTAGRAM_POST: ServiceDef = ServiceDef { name: "instagramPost", endpoint: "/rest/instagram_post", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 110000, filename: None };
pub static TIKTOK_PROFILE: ServiceDef = ServiceDef { name: "tiktokProfile", endpoint: "/rest/tiktok_profile", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 110000, filename: None };
pub static AMAZON_PRODUCT: ServiceDef = ServiceDef { name: "amazonProduct", endpoint: "/rest/amazon_product", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 110000, filename: None };
pub static X_PROFILE: ServiceDef = ServiceDef { name: "xProfile", endpoint: "/rest/x_profile", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 110000, filename: None };
pub static X_POST: ServiceDef = ServiceDef { name: "xPost", endpoint: "/rest/x_post", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 110000, filename: None };
pub static COUPANG_PRODUCT: ServiceDef = ServiceDef { name: "coupangProduct", endpoint: "/rest/coupang_product", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 110000, filename: None };
pub static NAVER_SHOPPING_PRODUCT: ServiceDef = ServiceDef { name: "naverShoppingProduct", endpoint: "/rest/naver_shopping_product", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 110000, filename: None };
pub static LINKEDIN_PROFILE: ServiceDef = ServiceDef { name: "linkedinProfile", endpoint: "/rest/linkedin_profile", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 110000, filename: None };
pub static LINKEDIN_COMPANY: ServiceDef = ServiceDef { name: "linkedinCompany", endpoint: "/rest/linkedin_company", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 110000, filename: None };
pub static LINKEDIN_JOB: ServiceDef = ServiceDef { name: "linkedinJob", endpoint: "/rest/linkedin_job", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 110000, filename: None };
pub static COURT_AUCTION: ServiceDef = ServiceDef { name: "courtAuction", endpoint: "/rest/court_auction", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static COURT_AUCTION_SEARCH: ServiceDef = ServiceDef { name: "courtAuctionSearch", endpoint: "/rest/court_auction_search", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 20000, filename: None };
pub static COURT_AUCTION_CHANGES: ServiceDef = ServiceDef { name: "courtAuctionChanges", endpoint: "/rest/court_auction_changes", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 20000, filename: None };
pub static COURT_AUCTION_PHOTOS: ServiceDef = ServiceDef { name: "courtAuctionPhotos", endpoint: "/rest/court_auction_photos", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static COURT_AUCTION_DOCS: ServiceDef = ServiceDef { name: "courtAuctionDocs", endpoint: "/rest/court_auction_docs", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static COURT_AUCTION_DOCS_STATUS: ServiceDef = ServiceDef { name: "courtAuctionDocsStatus", endpoint: "/rest/court_auction_docs/status", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 20000, filename: None };
pub static COURT_AUCTION_APPRAISAL: ServiceDef = ServiceDef { name: "courtAuctionAppraisal", endpoint: "/rest/court_auction_appraisal", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static COURT_AUCTION_APPRAISAL_STATUS: ServiceDef = ServiceDef { name: "courtAuctionAppraisalStatus", endpoint: "/rest/court_auction_appraisal/status", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 20000, filename: None };
pub static COURT_AUCTION_JOB: ServiceDef = ServiceDef { name: "courtAuctionJob", endpoint: "/rest/court_auction_jobs/{jobId}", method: Method::Get, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 20000, filename: None };
pub static COURT_AUCTION_JOB_FILE: ServiceDef = ServiceDef { name: "courtAuctionJobFile", endpoint: "/rest/court_auction_jobs/{jobId}/file", method: Method::Get, body: BodyKind::Form, output: OutputKind::Binary, timeout_ms: 120000, filename: Some("court_auction_file") };
pub static BID_NOTICE: ServiceDef = ServiceDef { name: "bidNotice", endpoint: "/rest/bid_notice", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static BID_AWARD: ServiceDef = ServiceDef { name: "bidAward", endpoint: "/rest/bid_award", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static DART_DISCLOSURE: ServiceDef = ServiceDef { name: "dartDisclosure", endpoint: "/rest/dart_disclosure", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static DART_COMPANY: ServiceDef = ServiceDef { name: "dartCompany", endpoint: "/rest/dart_company", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static DART_FINANCIALS: ServiceDef = ServiceDef { name: "dartFinancials", endpoint: "/rest/dart_financials", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static RTMS_TRADE: ServiceDef = ServiceDef { name: "rtmsTrade", endpoint: "/rest/rtms_trade", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static RTMS_RENT: ServiceDef = ServiceDef { name: "rtmsRent", endpoint: "/rest/rtms_rent", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static REGISTRY_DOC_VERIFY: ServiceDef = ServiceDef { name: "registryDocVerify", endpoint: "/rest/registry_doc_verify", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static REGISTRY_PDF_PARSE: ServiceDef = ServiceDef { name: "registryPdfParse", endpoint: "/rest/registry_pdf_parse", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 65000, filename: None };
pub static CORP_FINANCE: ServiceDef = ServiceDef { name: "corpFinance", endpoint: "/rest/corp_finance", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BUILDING_REGISTER: ServiceDef = ServiceDef { name: "buildingRegister", endpoint: "/rest/bldrgst", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static APP_REVIEWS: ServiceDef = ServiceDef { name: "appReviews", endpoint: "/rest/app_reviews", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static VEHICLE_EMISSION: ServiceDef = ServiceDef { name: "vehicleEmission", endpoint: "/rest/vehicle_emission", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 25000, filename: None };
pub static EXCHANGE_RATE: ServiceDef = ServiceDef { name: "exchangeRate", endpoint: "/rest/exchange_rate", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 25000, filename: None };
pub static VEHICLE_RECALL: ServiceDef = ServiceDef { name: "vehicleRecall", endpoint: "/rest/vehicle_recall", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static HIPASS_UNPAID: ServiceDef = ServiceDef { name: "hipassUnpaid", endpoint: "/rest/hipass_unpaid", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static BUILDING_USE_CHECK: ServiceDef = ServiceDef { name: "buildingUseCheck", endpoint: "/rest/building_use_check", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static REGISTRY_OWNER_MATCH: ServiceDef = ServiceDef { name: "registryOwnerMatch", endpoint: "/rest/registry_owner_match", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static REGISTRY_SECURED_RIGHTS: ServiceDef = ServiceDef { name: "registrySecuredRights", endpoint: "/rest/registry_secured_rights", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static REGISTRY_RESTRICTIONS: ServiceDef = ServiceDef { name: "registryRestrictions", endpoint: "/rest/registry_restrictions", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static JEONSE_REGISTRY_CHECK: ServiceDef = ServiceDef { name: "jeonseRegistryCheck", endpoint: "/rest/pkg_jeonse_registry_check", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static DEBARRED_CHECK: ServiceDef = ServiceDef { name: "debarredCheck", endpoint: "/rest/debarred_check", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static VEHICLE_FLOOD_CHECK: ServiceDef = ServiceDef { name: "vehicleFloodCheck", endpoint: "/rest/vehicle_flood_check", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static VEHICLE_RECALL_CHECK: ServiceDef = ServiceDef { name: "vehicleRecallCheck", endpoint: "/rest/vehicle_recall_check", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static USED_CAR_CHECK: ServiceDef = ServiceDef { name: "usedCarCheck", endpoint: "/rest/pkg_used_car_check", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static REGISTRY_TRUST_CHECK: ServiceDef = ServiceDef { name: "registryTrustCheck", endpoint: "/rest/registry_trust_check", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static REGISTRY_SHARED_OWNERSHIP: ServiceDef = ServiceDef { name: "registrySharedOwnership", endpoint: "/rest/registry_shared_ownership", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static BUILDING_AGE_CHECK: ServiceDef = ServiceDef { name: "buildingAgeCheck", endpoint: "/rest/building_age_check", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static BIZ_ACTIVE_CHECK: ServiceDef = ServiceDef { name: "bizActiveCheck", endpoint: "/rest/biz_active_check", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static BIZ_CEO_MATCH: ServiceDef = ServiceDef { name: "bizCeoMatch", endpoint: "/rest/biz_ceo_match", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static PARTNER_ONBOARDING_CHECK: ServiceDef = ServiceDef { name: "partnerOnboardingCheck", endpoint: "/rest/pkg_partner_onboarding", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static SALE_REGISTRY_CHECK: ServiceDef = ServiceDef { name: "saleRegistryCheck", endpoint: "/rest/pkg_sale_registry_check", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static VEHICLE_TAX_CALC: ServiceDef = ServiceDef { name: "vehicleTaxCalc", endpoint: "/rest/vehicle_tax_calc", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 15000, filename: None };
pub static GEO_STANDARDIZE: ServiceDef = ServiceDef { name: "geoStandardize", endpoint: "/rest/geo_standardize", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static GEO_BATCH_GEOCODE: ServiceDef = ServiceDef { name: "geoBatchGeocode", endpoint: "/rest/geo_batch_geocode", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_REVERSE: ServiceDef = ServiceDef { name: "geoReverse", endpoint: "/rest/geo_reverse", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 25000, filename: None };
pub static GEO_ADDRESS_SEARCH: ServiceDef = ServiceDef { name: "geoAddressSearch", endpoint: "/rest/geo_address_search", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static GEO_PLACE_SEARCH: ServiceDef = ServiceDef { name: "geoPlaceSearch", endpoint: "/rest/geo_place_search", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static GEO_ADMIN_CODE: ServiceDef = ServiceDef { name: "geoAdminCode", endpoint: "/rest/geo_admin_code", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 25000, filename: None };
pub static GEO_COMPARE_ADDRESS: ServiceDef = ServiceDef { name: "geoCompareAddress", endpoint: "/rest/geo_compare_address", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_MEASURE: ServiceDef = ServiceDef { name: "geoMeasure", endpoint: "/rest/geo_measure", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 25000, filename: None };
pub static GEO_GEOJSON_ANALYZE: ServiceDef = ServiceDef { name: "geoGeojsonAnalyze", endpoint: "/rest/geo_geojson_analyze", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 25000, filename: None };
pub static GEO_ADDRESS_QUALITY: ServiceDef = ServiceDef { name: "geoAddressQuality", endpoint: "/rest/geo_address_quality", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_ADDRESS_AUTOCOMPLETE: ServiceDef = ServiceDef { name: "geoAddressAutocomplete", endpoint: "/rest/geo_address_autocomplete", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 25000, filename: None };
pub static GEO_DISTRICT_BOUNDARY: ServiceDef = ServiceDef { name: "geoDistrictBoundary", endpoint: "/rest/geo_district_boundary", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_NEIGHBORHOOD: ServiceDef = ServiceDef { name: "geoNeighborhood", endpoint: "/rest/geo_neighborhood", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REGISTRY_REALESTATE_SEARCH: ServiceDef = ServiceDef { name: "registryRealestateSearch", endpoint: "/rest/registry_realestate_search", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 125000, filename: None };
pub static REGISTRY_CORPORATE_SEARCH: ServiceDef = ServiceDef { name: "registryCorporateSearch", endpoint: "/rest/registry_corporate_search", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 125000, filename: None };
pub static CREATE_REGISTRY_REALESTATE_JOB: ServiceDef = ServiceDef { name: "createRegistryRealestateJob", endpoint: "/rest/registry_realestate_jobs", method: Method::Post, body: BodyKind::Form, output: OutputKind::Binary, timeout_ms: 200000, filename: Some("registry.pdf") };
pub static CREATE_REGISTRY_CORPORATE_JOB: ServiceDef = ServiceDef { name: "createRegistryCorporateJob", endpoint: "/rest/registry_corporate_jobs", method: Method::Post, body: BodyKind::Form, output: OutputKind::Binary, timeout_ms: 200000, filename: Some("registry.pdf") };
pub static SCREENSHOT: ServiceDef = ServiceDef { name: "screenshot", endpoint: "/rest/url_screenshot", method: Method::Post, body: BodyKind::Form, output: OutputKind::Binary, timeout_ms: 75000, filename: Some("screenshot.jpeg") };
pub static YOUTUBE_METADATA: ServiceDef = ServiceDef { name: "youtubeMetadata", endpoint: "/rest/youtube_metadata", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static YOUTUBE_THUMBNAIL: ServiceDef = ServiceDef { name: "youtubeThumbnail", endpoint: "/rest/youtube_thumbnail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Binary, timeout_ms: 60000, filename: Some("thumbnail.jpg") };
pub static YOUTUBE_SUBTITLE_LIST: ServiceDef = ServiceDef { name: "youtubeSubtitleList", endpoint: "/rest/youtube_subtitle_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static YOUTUBE_SUBTITLE: ServiceDef = ServiceDef { name: "youtubeSubtitle", endpoint: "/rest/youtube_subtitle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Binary, timeout_ms: 60000, filename: Some("subtitle.vtt") };
pub static YOUTUBE_SEARCH: ServiceDef = ServiceDef { name: "youtubeSearch", endpoint: "/rest/youtube_search", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static YOUTUBE_CHANNEL: ServiceDef = ServiceDef { name: "youtubeChannel", endpoint: "/rest/youtube_channel", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static YOUTUBE_PLAYLIST: ServiceDef = ServiceDef { name: "youtubePlaylist", endpoint: "/rest/youtube_playlist", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static YOUTUBE_HASHTAG: ServiceDef = ServiceDef { name: "youtubeHashtag", endpoint: "/rest/youtube_hashtag", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static YOUTUBE_COMMENTS: ServiceDef = ServiceDef { name: "youtubeComments", endpoint: "/rest/youtube_comments", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 120000, filename: None };
pub static CREATE_TTS_JOB: ServiceDef = ServiceDef { name: "createTtsJob", endpoint: "/rest/tts/jobs", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static CREATE_VIDEO_JOB: ServiceDef = ServiceDef { name: "createVideoJob", endpoint: "/rest/seedance/jobs", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static HTML_TO_PDF: ServiceDef = ServiceDef { name: "htmlToPdf", endpoint: "/rest/html_to_pdf", method: Method::Post, body: BodyKind::Form, output: OutputKind::Binary, timeout_ms: 25000, filename: Some("document.pdf") };
pub static DOCUMENT_CREATE: ServiceDef = ServiceDef { name: "documentCreate", endpoint: "/rest/document_create", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static DOCUMENT_LIST: ServiceDef = ServiceDef { name: "documentList", endpoint: "/rest/document_list", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static DOCUMENT_GET: ServiceDef = ServiceDef { name: "documentGet", endpoint: "/rest/document_get", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static DOCUMENT_UPDATE: ServiceDef = ServiceDef { name: "documentUpdate", endpoint: "/rest/document_update", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static DOCUMENT_DELETE: ServiceDef = ServiceDef { name: "documentDelete", endpoint: "/rest/document_delete", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static DOCUMENT_AI_WRITE: ServiceDef = ServiceDef { name: "documentAiWrite", endpoint: "/rest/document_ai_write", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 65000, filename: None };
pub static DOCUMENT_QUOTE: ServiceDef = ServiceDef { name: "documentQuote", endpoint: "/rest/document_quote", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static DOCUMENT_DOWNLOAD: ServiceDef = ServiceDef { name: "documentDownload", endpoint: "/rest/document_download", method: Method::Post, body: BodyKind::Json, output: OutputKind::Binary, timeout_ms: 30000, filename: Some("document.docx") };
pub static DOCUMENT_QUOTA: ServiceDef = ServiceDef { name: "documentQuota", endpoint: "/rest/document_quota", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static DOCUMENT_TEMPLATE: ServiceDef = ServiceDef { name: "documentTemplate", endpoint: "/rest/document_template", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static DOCUMENT_TEMPLATES: ServiceDef = ServiceDef { name: "documentTemplates", endpoint: "/rest/document_templates", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static DOCUMENT_ASSIST: ServiceDef = ServiceDef { name: "documentAssist", endpoint: "/rest/document_assist", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 65000, filename: None };
pub static DOCUMENT_REVIEW: ServiceDef = ServiceDef { name: "documentReview", endpoint: "/rest/document_review", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 65000, filename: None };
pub static DOCUMENT_ATTACHMENT_LIST: ServiceDef = ServiceDef { name: "documentAttachmentList", endpoint: "/rest/document_attachment_list", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static DOCUMENT_ATTACHMENT_ADD: ServiceDef = ServiceDef { name: "documentAttachmentAdd", endpoint: "/rest/document_attachment_add", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static DOCUMENT_ATTACHMENT_REMOVE: ServiceDef = ServiceDef { name: "documentAttachmentRemove", endpoint: "/rest/document_attachment_remove", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static DOCUMENT_DOWNLOAD_BUNDLE: ServiceDef = ServiceDef { name: "documentDownloadBundle", endpoint: "/rest/document_download_bundle", method: Method::Post, body: BodyKind::Json, output: OutputKind::Binary, timeout_ms: 60000, filename: Some("document.zip") };
pub static DOCUMENT_DOWNLOAD_PDF: ServiceDef = ServiceDef { name: "documentDownloadPdf", endpoint: "/rest/document_download_pdf", method: Method::Post, body: BodyKind::Json, output: OutputKind::Binary, timeout_ms: 60000, filename: Some("document.pdf") };
pub static DOCUMENT_WORKFLOW_QUOTE: ServiceDef = ServiceDef { name: "documentWorkflowQuote", endpoint: "/rest/document_workflow_quote", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static DOCUMENT_WORKFLOW_START: ServiceDef = ServiceDef { name: "documentWorkflowStart", endpoint: "/rest/document_workflow_start", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static DOCUMENT_WORKFLOW_GET: ServiceDef = ServiceDef { name: "documentWorkflowGet", endpoint: "/rest/document_workflow_get", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static DOCUMENT_WORKFLOW_ANSWER: ServiceDef = ServiceDef { name: "documentWorkflowAnswer", endpoint: "/rest/document_workflow_answer", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static DOCUMENT_WORKFLOW_APPLY: ServiceDef = ServiceDef { name: "documentWorkflowApply", endpoint: "/rest/document_workflow_apply", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static DOCUMENT_WORKFLOW_CANCEL: ServiceDef = ServiceDef { name: "documentWorkflowCancel", endpoint: "/rest/document_workflow_cancel", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static DOCUMENT_VERIFY: ServiceDef = ServiceDef { name: "documentVerify", endpoint: "/rest/document_verify", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static DOCUMENT_FINALIZE: ServiceDef = ServiceDef { name: "documentFinalize", endpoint: "/rest/document_finalize", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static FORM_DOCUMENT: ServiceDef = ServiceDef { name: "formDocument", endpoint: "/rest/form_document", method: Method::Post, body: BodyKind::Json, output: OutputKind::Binary, timeout_ms: 40000, filename: Some("document.pdf") };
pub static FORM_BUNDLE: ServiceDef = ServiceDef { name: "formBundle", endpoint: "/rest/form_document_batch", method: Method::Post, body: BodyKind::Form, output: OutputKind::Binary, timeout_ms: 120000, filename: Some("forms_bundle.zip") };
pub static FORM_LIST: ServiceDef = ServiceDef { name: "formList", endpoint: "/rest/form_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 20000, filename: None };
pub static FORM_FIELDS: ServiceDef = ServiceDef { name: "formFields", endpoint: "/rest/form_fields", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 20000, filename: None };
pub static FORM_PREVIEW: ServiceDef = ServiceDef { name: "formPreview", endpoint: "/rest/form_preview", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 20000, filename: None };
pub static FORM_AI_FILL: ServiceDef = ServiceDef { name: "formAiFill", endpoint: "/rest/form_ai_fill", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static JSON_TO_EXCEL: ServiceDef = ServiceDef { name: "jsonToExcel", endpoint: "/rest/json_to_excel", method: Method::Post, body: BodyKind::Form, output: OutputKind::Binary, timeout_ms: 45000, filename: Some("data.xlsx") };
pub static SUMMARIZE: ServiceDef = ServiceDef { name: "summarize", endpoint: "/rest/llm/text_summary", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 75000, filename: None };
pub static POLISH: ServiceDef = ServiceDef { name: "polish", endpoint: "/rest/llm/text_polish", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 105000, filename: None };
pub static GENERATE_IMAGES: ServiceDef = ServiceDef { name: "generateImages", endpoint: "/rest/image-generation/generate", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 190000, filename: None };
pub static REQUEST_EMPLOYMENT: ServiceDef = ServiceDef { name: "requestEmployment", endpoint: "/rest/req_employment", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PERSONAL_INCOME: ServiceDef = ServiceDef { name: "requestPersonalIncome", endpoint: "/rest/req_personal_income", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NPS_JOIN_HISTORY: ServiceDef = ServiceDef { name: "requestNpsJoinHistory", endpoint: "/rest/req_nps_join_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NPS_DEDUCTION_CERT: ServiceDef = ServiceDef { name: "requestNpsDeductionCert", endpoint: "/rest/req_nps_deduction_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NPS_CAREER_HISTORY: ServiceDef = ServiceDef { name: "requestNpsCareerHistory", endpoint: "/rest/req_nps_career_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NPS_JOIN_CERT: ServiceDef = ServiceDef { name: "requestNpsJoinCert", endpoint: "/rest/req_nps_join_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NPS_CAREER_CERT: ServiceDef = ServiceDef { name: "requestNpsCareerCert", endpoint: "/rest/req_nps_career_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NPS_LUMP_SUM_CERT: ServiceDef = ServiceDef { name: "requestNpsLumpSumCert", endpoint: "/rest/req_nps_lump_sum_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NPS_REHABILITATION_CERT: ServiceDef = ServiceDef { name: "requestNpsRehabilitationCert", endpoint: "/rest/req_nps_rehabilitation_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NPS_PENSION_TAX_CERT: ServiceDef = ServiceDef { name: "requestNpsPensionTaxCert", endpoint: "/rest/req_nps_pension_tax_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NPS_PENSION_PAYMENT_CERT: ServiceDef = ServiceDef { name: "requestNpsPensionPaymentCert", endpoint: "/rest/req_nps_pension_payment_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NPS_MEMBER_CERT: ServiceDef = ServiceDef { name: "requestNpsMemberCert", endpoint: "/rest/req_nps_member_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NPS_PAID_CERT: ServiceDef = ServiceDef { name: "requestNpsPaidCert", endpoint: "/rest/req_nps_paid_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NPS_CONTRIBUTION_UNPAID_CERT: ServiceDef = ServiceDef { name: "requestNpsContributionUnpaidCert", endpoint: "/rest/req_nps_contribution_unpaid_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_DRIVING_LICENSE: ServiceDef = ServiceDef { name: "requestDrivingLicense", endpoint: "/rest/req_driving_license", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_DRIVING_LICENSE_VALID: ServiceDef = ServiceDef { name: "requestDrivingLicenseValid", endpoint: "/rest/req_driving_license_valid", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HEALTH_CHECKUP: ServiceDef = ServiceDef { name: "requestHealthCheckup", endpoint: "/rest/req_health_checkup", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_CASH_RECEIPT_DEDUCTION: ServiceDef = ServiceDef { name: "requestCashReceiptDeduction", endpoint: "/rest/req_cash_receipt_deduction", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_TAX_RETURN_HISTORY: ServiceDef = ServiceDef { name: "requestTaxReturnHistory", endpoint: "/rest/req_tax_return_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_INCOME_AMOUNT_CERT: ServiceDef = ServiceDef { name: "requestIncomeAmountCert", endpoint: "/rest/req_income_amount_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static REQUEST_PENSION_CREDIT_CERT: ServiceDef = ServiceDef { name: "requestPensionCreditCert", endpoint: "/rest/req_pension_credit_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static REQUEST_FACT_CERT: ServiceDef = ServiceDef { name: "requestFactCert", endpoint: "/rest/req_fact_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static REQUEST_TAX_CLEARANCE_CERT: ServiceDef = ServiceDef { name: "requestTaxClearanceCert", endpoint: "/rest/req_tax_clearance_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static REQUEST_INCOME_CERT_BUNDLE: ServiceDef = ServiceDef { name: "requestIncomeCertBundle", endpoint: "/rest/req_income_cert_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static REQUEST_BUSINESS_CERT_BUNDLE: ServiceDef = ServiceDef { name: "requestBusinessCertBundle", endpoint: "/rest/req_business_cert_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static REQUEST_BUSINESS_REGISTRATION_CERT: ServiceDef = ServiceDef { name: "requestBusinessRegistrationCert", endpoint: "/rest/req_business_registration_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static REQUEST_VAT_TAX_BASE_CERT: ServiceDef = ServiceDef { name: "requestVatTaxBaseCert", endpoint: "/rest/req_vat_tax_base_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static REQUEST_FINANCIAL_STATEMENT_CERT: ServiceDef = ServiceDef { name: "requestFinancialStatementCert", endpoint: "/rest/req_financial_statement_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static REQUEST_CLOSURE_CERT: ServiceDef = ServiceDef { name: "requestClosureCert", endpoint: "/rest/req_closure_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static REQUEST_RESIDENT_REGISTRATION: ServiceDef = ServiceDef { name: "requestResidentRegistration", endpoint: "/rest/req_resident_registration", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_RESIDENT_REGISTRATION_CHO: ServiceDef = ServiceDef { name: "requestResidentRegistrationCho", endpoint: "/rest/req_resident_registration_cho", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_GOV24_BUNDLE: ServiceDef = ServiceDef { name: "requestGov24Bundle", endpoint: "/rest/req_gov24_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_VEHICLE_REGISTER_DOC: ServiceDef = ServiceDef { name: "requestVehicleRegisterDoc", endpoint: "/rest/req_vehicle_register_doc", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NPS_BUNDLE: ServiceDef = ServiceDef { name: "requestNpsBundle", endpoint: "/rest/req_nps_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HOMETAX_BUNDLE: ServiceDef = ServiceDef { name: "requestHometaxBundle", endpoint: "/rest/req_hometax_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static REQUEST_HOMETAX_BIZ_BUNDLE: ServiceDef = ServiceDef { name: "requestHometaxBizBundle", endpoint: "/rest/req_hometax_biz_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static REQUEST_EFINE_LICENSE_INFO: ServiceDef = ServiceDef { name: "requestEfineLicenseInfo", endpoint: "/rest/req_efine_license_info", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_EFINE_PENALTY_POINTS: ServiceDef = ServiceDef { name: "requestEfinePenaltyPoints", endpoint: "/rest/req_efine_penalty_points", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_EFINE_LICENSE_SUSPENSION: ServiceDef = ServiceDef { name: "requestEfineLicenseSuspension", endpoint: "/rest/req_efine_license_suspension", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_EFINE_LICENSE_INCAPACITY: ServiceDef = ServiceDef { name: "requestEfineLicenseIncapacity", endpoint: "/rest/req_efine_license_incapacity", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_EFINE_INTERNATIONAL_LICENSE: ServiceDef = ServiceDef { name: "requestEfineInternationalLicense", endpoint: "/rest/req_efine_international_license", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_EFINE_MUIN_LIST: ServiceDef = ServiceDef { name: "requestEfineMuinList", endpoint: "/rest/req_efine_muin_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_EFINE_FINE_UNPAID: ServiceDef = ServiceDef { name: "requestEfineFineUnpaid", endpoint: "/rest/req_efine_fine_unpaid", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_EFINE_FINE_PAID: ServiceDef = ServiceDef { name: "requestEfineFinePaid", endpoint: "/rest/req_efine_fine_paid", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_EFINE_PENALTY_UNPAID: ServiceDef = ServiceDef { name: "requestEfinePenaltyUnpaid", endpoint: "/rest/req_efine_penalty_unpaid", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_EFINE_PENALTY_PAID: ServiceDef = ServiceDef { name: "requestEfinePenaltyPaid", endpoint: "/rest/req_efine_penalty_paid", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_EFINE_VIOLATION_CHECK: ServiceDef = ServiceDef { name: "requestEfineViolationCheck", endpoint: "/rest/req_efine_violation_check", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_EFINE_ACCIDENT_CONFIRM: ServiceDef = ServiceDef { name: "requestEfineAccidentConfirm", endpoint: "/rest/req_efine_accident_confirm", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_EFINE_BUNDLE: ServiceDef = ServiceDef { name: "requestEfineBundle", endpoint: "/rest/req_efine_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static REQUEST_EMPLOYMENT_INSURANCE_BURDEN: ServiceDef = ServiceDef { name: "requestEmploymentInsuranceBurden", endpoint: "/rest/req_employment_insurance_burden", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_GWANGJU_WATER_BILL: ServiceDef = ServiceDef { name: "requestGwangjuWaterBill", endpoint: "/rest/req_gwangju_water_bill", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_TECH_CERT_VERIFY: ServiceDef = ServiceDef { name: "requestTechCertVerify", endpoint: "/rest/req_tech_cert_verify", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SOCIAL_INSURANCE_WORKPLACE: ServiceDef = ServiceDef { name: "requestSocialInsuranceWorkplace", endpoint: "/rest/req_social_insurance_workplace", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NHIS_PREMIUM_STATUS: ServiceDef = ServiceDef { name: "requestNhisPremiumStatus", endpoint: "/rest/req_nhis_premium_status", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_ACCIDENT_FREE7Y: ServiceDef = ServiceDef { name: "requestAccidentFree7y", endpoint: "/rest/req_accident_free_7y", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_FRANCHISE_SALES_TOTAL: ServiceDef = ServiceDef { name: "requestFranchiseSalesTotal", endpoint: "/rest/req_franchise_sales_total", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_BIZ_PURCHASE_TOTAL: ServiceDef = ServiceDef { name: "requestBizPurchaseTotal", endpoint: "/rest/req_biz_purchase_total", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_CONSUMER_USAGE_TOTAL: ServiceDef = ServiceDef { name: "requestConsumerUsageTotal", endpoint: "/rest/req_consumer_usage_total", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_STANDARD_PAY_HISTORY: ServiceDef = ServiceDef { name: "requestStandardPayHistory", endpoint: "/rest/req_standard_pay_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PASSPORT_STATUS: ServiceDef = ServiceDef { name: "requestPassportStatus", endpoint: "/rest/req_passport_status", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PASSPORT_HISTORY: ServiceDef = ServiceDef { name: "requestPassportHistory", endpoint: "/rest/req_passport_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static WEB_SCRAPE: ServiceDef = ServiceDef { name: "webScrape", endpoint: "/rest/web_scrape", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static WEB_READER: ServiceDef = ServiceDef { name: "webReader", endpoint: "/rest/web_reader", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static WEB_MAP: ServiceDef = ServiceDef { name: "webMap", endpoint: "/rest/web_map", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static WEB_LINKS: ServiceDef = ServiceDef { name: "webLinks", endpoint: "/rest/web_links", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static WEB_METADATA: ServiceDef = ServiceDef { name: "webMetadata", endpoint: "/rest/web_metadata", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static WEB_SITEMAP: ServiceDef = ServiceDef { name: "webSitemap", endpoint: "/rest/web_sitemap", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static WEB_PARSE_PDF: ServiceDef = ServiceDef { name: "webParsePdf", endpoint: "/rest/web_parse_pdf", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static WEB_DIFF: ServiceDef = ServiceDef { name: "webDiff", endpoint: "/rest/web_diff", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static WEB_EXTRACT: ServiceDef = ServiceDef { name: "webExtract", endpoint: "/rest/web_extract", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 120000, filename: None };
pub static WEB_SITE_SEARCH: ServiceDef = ServiceDef { name: "webSiteSearch", endpoint: "/rest/web_site_search", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 120000, filename: None };
pub static WEB_SEARCH: ServiceDef = ServiceDef { name: "webSearch", endpoint: "/rest/web_search", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 180000, filename: None };
pub static WEB_CRAWL: ServiceDef = ServiceDef { name: "webCrawl", endpoint: "/rest/web_crawl", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 180000, filename: None };
pub static WEB_BATCH_SCRAPE: ServiceDef = ServiceDef { name: "webBatchScrape", endpoint: "/rest/web_batch_scrape", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 180000, filename: None };
pub static PRICE_WATCH: ServiceDef = ServiceDef { name: "priceWatch", endpoint: "/rest/price_watch", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static SUBSIDY_PROGRAM: ServiceDef = ServiceDef { name: "subsidyProgram", endpoint: "/rest/subsidy_program", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static COMPANY_NEWS: ServiceDef = ServiceDef { name: "companyNews", endpoint: "/rest/company_news", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static REALESTATE_NEWS: ServiceDef = ServiceDef { name: "realestateNews", endpoint: "/rest/realestate_news", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static GET_WEB_JOB: ServiceDef = ServiceDef { name: "getWebJob", endpoint: "/rest/web_jobs/status", method: Method::Get, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static WEB_LLMSTXT: ServiceDef = ServiceDef { name: "webLlmstxt", endpoint: "/rest/web_llmstxt", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 150000, filename: None };
pub static WEB_RESEARCH: ServiceDef = ServiceDef { name: "webResearch", endpoint: "/rest/web_research", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 200000, filename: None };
pub static FIRECRAWL_SCRAPE: ServiceDef = ServiceDef { name: "firecrawlScrape", endpoint: "/rest/v1/scrape", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static FIRECRAWL_MAP: ServiceDef = ServiceDef { name: "firecrawlMap", endpoint: "/rest/v1/map", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static FIRECRAWL_CRAWL: ServiceDef = ServiceDef { name: "firecrawlCrawl", endpoint: "/rest/v1/crawl", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 180000, filename: None };
pub static FIRECRAWL_SEARCH: ServiceDef = ServiceDef { name: "firecrawlSearch", endpoint: "/rest/v1/search", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 120000, filename: None };
pub static FIRECRAWL_BATCH_SCRAPE: ServiceDef = ServiceDef { name: "firecrawlBatchScrape", endpoint: "/rest/v1/batch/scrape", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 180000, filename: None };
pub static FIRECRAWL_EXTRACT: ServiceDef = ServiceDef { name: "firecrawlExtract", endpoint: "/rest/v1/extract", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 180000, filename: None };
pub static JINA_SEARCH: ServiceDef = ServiceDef { name: "jinaSearch", endpoint: "/rest/jina/search", method: Method::Get, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 120000, filename: None };
pub static FIRECRAWL_LLMSTXT: ServiceDef = ServiceDef { name: "firecrawlLlmstxt", endpoint: "/rest/v2/llmstxt", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 150000, filename: None };
pub static FIRECRAWL_DEEP_RESEARCH: ServiceDef = ServiceDef { name: "firecrawlDeepResearch", endpoint: "/rest/v2/deep-research", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 200000, filename: None };
pub static JINA_READER_POST: ServiceDef = ServiceDef { name: "jinaReaderPost", endpoint: "/rest/r", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static JINA_DEEP_SEARCH: ServiceDef = ServiceDef { name: "jinaDeepSearch", endpoint: "/rest/deepsearch/v1/chat/completions", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 200000, filename: None };
pub static PUBLIC_PRICE: ServiceDef = ServiceDef { name: "publicPrice", endpoint: "/rest/public_price", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 63000, filename: None };
pub static COURT_AUCTION_ADDRESS: ServiceDef = ServiceDef { name: "courtAuctionAddress", endpoint: "/rest/court_auction_address", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static COURT_AUCTION_ESTIMATE: ServiceDef = ServiceDef { name: "courtAuctionEstimate", endpoint: "/rest/court_auction_estimate", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static COURT_AUCTION_STATS: ServiceDef = ServiceDef { name: "courtAuctionStats", endpoint: "/rest/court_auction_stats", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static COURT_AUCTION_MARKET: ServiceDef = ServiceDef { name: "courtAuctionMarket", endpoint: "/rest/court_auction_market", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static COURT_AUCTION_RIGHTS: ServiceDef = ServiceDef { name: "courtAuctionRights", endpoint: "/rest/court_auction_rights", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 63000, filename: None };
pub static COURT_AUCTION_REPORT: ServiceDef = ServiceDef { name: "courtAuctionReport", endpoint: "/rest/court_auction_report", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 70000, filename: None };
pub static COURT_AUCTION_AI: ServiceDef = ServiceDef { name: "courtAuctionAi", endpoint: "/rest/court_auction_ai", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 78000, filename: None };
pub static COURT_AUCTION_BID_CALC: ServiceDef = ServiceDef { name: "courtAuctionBidCalc", endpoint: "/rest/court_auction_bid_calc", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static COURT_AUCTION_BATCH: ServiceDef = ServiceDef { name: "courtAuctionBatch", endpoint: "/rest/court_auction_batch", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 130000, filename: None };
pub static COURT_AUCTION_BRIEF: ServiceDef = ServiceDef { name: "courtAuctionBrief", endpoint: "/rest/court_auction_brief", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 70000, filename: None };
pub static COURT_AUCTION_RECOMMEND: ServiceDef = ServiceDef { name: "courtAuctionRecommend", endpoint: "/rest/court_auction_recommend", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 78000, filename: None };
pub static COURT_AUCTION_COMPARE: ServiceDef = ServiceDef { name: "courtAuctionCompare", endpoint: "/rest/court_auction_compare", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 100000, filename: None };
pub static COURT_AUCTION_INVESTMENT: ServiceDef = ServiceDef { name: "courtAuctionInvestment", endpoint: "/rest/court_auction_investment", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static COURT_AUCTION_MARKET_REPORT: ServiceDef = ServiceDef { name: "courtAuctionMarketReport", endpoint: "/rest/court_auction_market_report", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 85000, filename: None };
pub static GEOCODE: ServiceDef = ServiceDef { name: "geocode", endpoint: "/rest/geocode", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 55000, filename: None };
pub static BIZ_SEARCH_PRO: ServiceDef = ServiceDef { name: "bizSearchPro", endpoint: "/rest/biz_search_pro", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_MARKETING: ServiceDef = ServiceDef { name: "bizSearchMarketing", endpoint: "/rest/biz_search_marketing", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_MOBILE: ServiceDef = ServiceDef { name: "bizSearchMobile", endpoint: "/rest/biz_search_mobile", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_EMAIL: ServiceDef = ServiceDef { name: "bizSearchEmail", endpoint: "/rest/biz_search_email", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_SELLER: ServiceDef = ServiceDef { name: "bizSearchSeller", endpoint: "/rest/biz_search_seller", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_FRESH: ServiceDef = ServiceDef { name: "bizSearchFresh", endpoint: "/rest/biz_search_fresh", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_CLOSED: ServiceDef = ServiceDef { name: "bizSearchClosed", endpoint: "/rest/biz_search_closed", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_FOOD: ServiceDef = ServiceDef { name: "bizSearchFood", endpoint: "/rest/biz_search_food", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_CAFE: ServiceDef = ServiceDef { name: "bizSearchCafe", endpoint: "/rest/biz_search_cafe", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_MEDICAL: ServiceDef = ServiceDef { name: "bizSearchMedical", endpoint: "/rest/biz_search_medical", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_BEAUTY: ServiceDef = ServiceDef { name: "bizSearchBeauty", endpoint: "/rest/biz_search_beauty", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_ACADEMY: ServiceDef = ServiceDef { name: "bizSearchAcademy", endpoint: "/rest/biz_search_academy", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_FACTORY: ServiceDef = ServiceDef { name: "bizSearchFactory", endpoint: "/rest/biz_search_factory", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_IT: ServiceDef = ServiceDef { name: "bizSearchIt", endpoint: "/rest/biz_search_it", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_CONSTRUCTION: ServiceDef = ServiceDef { name: "bizSearchConstruction", endpoint: "/rest/biz_search_construction", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_REALTY: ServiceDef = ServiceDef { name: "bizSearchRealty", endpoint: "/rest/biz_search_realty", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_REGION: ServiceDef = ServiceDef { name: "bizSearchRegion", endpoint: "/rest/biz_search_region", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_NEARBY: ServiceDef = ServiceDef { name: "bizSearchNearby", endpoint: "/rest/biz_search_nearby", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_SCALE: ServiceDef = ServiceDef { name: "bizSearchScale", endpoint: "/rest/biz_search_scale", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_FINANCE: ServiceDef = ServiceDef { name: "bizSearchFinance", endpoint: "/rest/biz_search_finance", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_VENTURE: ServiceDef = ServiceDef { name: "bizSearchVenture", endpoint: "/rest/biz_search_venture", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_PROCUREMENT: ServiceDef = ServiceDef { name: "bizSearchProcurement", endpoint: "/rest/biz_search_procurement", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_SEARCH_STATS: ServiceDef = ServiceDef { name: "bizSearchStats", endpoint: "/rest/biz_search_stats", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_PACKAGE_LEAD: ServiceDef = ServiceDef { name: "bizPackageLead", endpoint: "/rest/biz_package_lead", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_PACKAGE_COMPANY: ServiceDef = ServiceDef { name: "bizPackageCompany", endpoint: "/rest/biz_package_company", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_PACKAGE_REGION: ServiceDef = ServiceDef { name: "bizPackageRegion", endpoint: "/rest/biz_package_region", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 33000, filename: None };
pub static BIZ_BULK_MATCH: ServiceDef = ServiceDef { name: "bizBulkMatch", endpoint: "/rest/biz_bulk_match", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_ADDRESS_HISTORY: ServiceDef = ServiceDef { name: "bizAddressHistory", endpoint: "/rest/biz_address_history", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_WORKFORCE: ServiceDef = ServiceDef { name: "bizWorkforce", endpoint: "/rest/biz_workforce", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_BID_PROFILE: ServiceDef = ServiceDef { name: "bizBidProfile", endpoint: "/rest/biz_bid_profile", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_CHANGE_FEED: ServiceDef = ServiceDef { name: "bizChangeFeed", endpoint: "/rest/biz_change_feed", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_DATA_FILE: ServiceDef = ServiceDef { name: "bizDataFile", endpoint: "/rest/biz_data_file", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static VEHICLE_VIN: ServiceDef = ServiceDef { name: "vehicleVin", endpoint: "/rest/vehicle_vin", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static VEHICLE_MAINTENANCE_KIT: ServiceDef = ServiceDef { name: "vehicleMaintenanceKit", endpoint: "/rest/vehicle_maintenance_kit", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static IP_INTEL: ServiceDef = ServiceDef { name: "ipIntel", endpoint: "/rest/ip_intel", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static REQUEST_FAMILY_CERT_BASIC: ServiceDef = ServiceDef { name: "requestFamilyCertBasic", endpoint: "/rest/req_family_cert_basic", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_FAMILY_CERT_FAMILY: ServiceDef = ServiceDef { name: "requestFamilyCertFamily", endpoint: "/rest/req_family_cert_family", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_FAMILY_CERT_MARRIAGE: ServiceDef = ServiceDef { name: "requestFamilyCertMarriage", endpoint: "/rest/req_family_cert_marriage", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_FAMILY_CERT_BASIC_DETAIL: ServiceDef = ServiceDef { name: "requestFamilyCertBasicDetail", endpoint: "/rest/req_family_cert_basic_detail", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_FAMILY_CERT_FAMILY_DETAIL: ServiceDef = ServiceDef { name: "requestFamilyCertFamilyDetail", endpoint: "/rest/req_family_cert_family_detail", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_FAMILY_CERT_MARRIAGE_DETAIL: ServiceDef = ServiceDef { name: "requestFamilyCertMarriageDetail", endpoint: "/rest/req_family_cert_marriage_detail", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_FAMILY_CERT_ADOPTION: ServiceDef = ServiceDef { name: "requestFamilyCertAdoption", endpoint: "/rest/req_family_cert_adoption", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_FAMILY_CERT_ADOPTION_DETAIL: ServiceDef = ServiceDef { name: "requestFamilyCertAdoptionDetail", endpoint: "/rest/req_family_cert_adoption_detail", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_FAMILY_CERT_FULL_ADOPTION: ServiceDef = ServiceDef { name: "requestFamilyCertFullAdoption", endpoint: "/rest/req_family_cert_full_adoption", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_FAMILY_CERT_FULL_ADOPTION_DETAIL: ServiceDef = ServiceDef { name: "requestFamilyCertFullAdoptionDetail", endpoint: "/rest/req_family_cert_full_adoption_detail", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NHIS_PAYMENT_CERTIFICATE: ServiceDef = ServiceDef { name: "requestNhisPaymentCertificate", endpoint: "/rest/req_nhis_payment_certificate", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WITHHOLDING_SUBMIT_HISTORY: ServiceDef = ServiceDef { name: "requestWithholdingSubmitHistory", endpoint: "/rest/req_withholding_submit_history", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WAGE_INCOME_STATEMENT: ServiceDef = ServiceDef { name: "requestWageIncomeStatement", endpoint: "/rest/req_wage_income_statement", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_VEHICLE_OWNER_VERIFY: ServiceDef = ServiceDef { name: "requestVehicleOwnerVerify", endpoint: "/rest/req_vehicle_owner_verify", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IMMIGRATION_FACT_CERT: ServiceDef = ServiceDef { name: "requestImmigrationFactCert", endpoint: "/rest/req_immigration_fact_cert", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NHIS_BUNDLE: ServiceDef = ServiceDef { name: "requestNhisBundle", endpoint: "/rest/req_nhis_bundle", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_FAMILY_CERT_BUNDLE: ServiceDef = ServiceDef { name: "requestFamilyCertBundle", endpoint: "/rest/req_family_cert_bundle", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NPS_CERT_BUNDLE: ServiceDef = ServiceDef { name: "requestNpsCertBundle", endpoint: "/rest/req_nps_cert_bundle", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NPS_INSOLVENCY_BUNDLE: ServiceDef = ServiceDef { name: "requestNpsInsolvencyBundle", endpoint: "/rest/req_nps_insolvency_bundle", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_DRIVER_HIRING_CHECK: ServiceDef = ServiceDef { name: "requestPkgDriverHiringCheck", endpoint: "/rest/req_pkg_driver_hiring_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_CAREER_VERIFICATION: ServiceDef = ServiceDef { name: "requestPkgCareerVerification", endpoint: "/rest/req_pkg_career_verification", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_YEAR_END_TAX_CHECK: ServiceDef = ServiceDef { name: "requestPkgYearEndTaxCheck", endpoint: "/rest/req_pkg_year_end_tax_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_PERSONAL_REHABILITATION_CHECK: ServiceDef = ServiceDef { name: "requestPkgPersonalRehabilitationCheck", endpoint: "/rest/req_pkg_personal_rehabilitation_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_BUSINESS_LOAN_CHECK: ServiceDef = ServiceDef { name: "requestPkgBusinessLoanCheck", endpoint: "/rest/req_pkg_business_loan_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_BUSINESS_CLOSURE_CHECK: ServiceDef = ServiceDef { name: "requestPkgBusinessClosureCheck", endpoint: "/rest/req_pkg_business_closure_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_RENTAL_ELIGIBILITY_CHECK: ServiceDef = ServiceDef { name: "requestPkgRentalEligibilityCheck", endpoint: "/rest/req_pkg_rental_eligibility_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_TRAFFIC_ACCIDENT_CHECK: ServiceDef = ServiceDef { name: "requestPkgTrafficAccidentCheck", endpoint: "/rest/req_pkg_traffic_accident_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_HEALTHCARE_CHECK: ServiceDef = ServiceDef { name: "requestPkgHealthcareCheck", endpoint: "/rest/req_pkg_healthcare_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_VAT_FILING_CHECK: ServiceDef = ServiceDef { name: "requestPkgVatFilingCheck", endpoint: "/rest/req_pkg_vat_filing_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_FRANCHISE_SALES_CHECK: ServiceDef = ServiceDef { name: "requestPkgFranchiseSalesCheck", endpoint: "/rest/req_pkg_franchise_sales_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_COUNTERPARTY_DOCS_CHECK: ServiceDef = ServiceDef { name: "requestPkgCounterpartyDocsCheck", endpoint: "/rest/req_pkg_counterparty_docs_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static VEHICLE_TOTAL_CHECK: ServiceDef = ServiceDef { name: "vehicleTotalCheck", endpoint: "/rest/pkg_vehicle_total_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static REALESTATE_TOTAL_CHECK: ServiceDef = ServiceDef { name: "realestateTotalCheck", endpoint: "/rest/pkg_realestate_total_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static THREAT_IP_CHECK: ServiceDef = ServiceDef { name: "threatIpCheck", endpoint: "/rest/threat_ip_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static THREAT_WALLET_CHECK: ServiceDef = ServiceDef { name: "threatWalletCheck", endpoint: "/rest/threat_wallet_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static THREAT_PHONE_CHECK: ServiceDef = ServiceDef { name: "threatPhoneCheck", endpoint: "/rest/threat_phone_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static THREAT_IP_LIST: ServiceDef = ServiceDef { name: "threatIpList", endpoint: "/rest/threat_ip_list", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_THREAT: ServiceDef = ServiceDef { name: "ipThreat", endpoint: "/rest/ip_threat", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_THREAT_BULK: ServiceDef = ServiceDef { name: "ipThreatBulk", endpoint: "/rest/ip_threat/bulk", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_THREAT_FEED: ServiceDef = ServiceDef { name: "ipThreatFeed", endpoint: "/rest/ip_threat/feed", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static REGISTRY_AI_ANALYSIS: ServiceDef = ServiceDef { name: "registryAiAnalysis", endpoint: "/rest/registry_ai_analysis", method: Method::Post, body: BodyKind::Json, output: OutputKind::Auto, timeout_ms: 145000, filename: Some("registry_ai_report.pdf") };
pub static REGISTRY_REALESTATE_AI: ServiceDef = ServiceDef { name: "registryRealestateAi", endpoint: "/rest/registry_realestate_ai", method: Method::Post, body: BodyKind::Json, output: OutputKind::Auto, timeout_ms: 240000, filename: Some("registry_ai_report.pdf") };
pub static COURT_AUCTION_RIGHTS_AI_REQUEST: ServiceDef = ServiceDef { name: "courtAuctionRightsAiRequest", endpoint: "/rest/court_auction_rights_ai/request", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static COURT_AUCTION_RIGHTS_AI_RESULT: ServiceDef = ServiceDef { name: "courtAuctionRightsAiResult", endpoint: "/rest/court_auction_rights_ai/result", method: Method::Post, body: BodyKind::Json, output: OutputKind::Auto, timeout_ms: 120000, filename: Some("court_auction_rights_ai.pdf") };
pub static COURT_AUCTION_RIGHTS_AI: ServiceDef = ServiceDef { name: "courtAuctionRightsAi", endpoint: "/rest/court_auction_rights_ai", method: Method::Post, body: BodyKind::Json, output: OutputKind::Auto, timeout_ms: 600000, filename: Some("court_auction_rights_ai.pdf") };
pub static COURT_AUCTION_TOTAL_AI_REQUEST: ServiceDef = ServiceDef { name: "courtAuctionTotalAiRequest", endpoint: "/rest/court_auction_total_ai/request", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static COURT_AUCTION_TOTAL_AI_RESULT: ServiceDef = ServiceDef { name: "courtAuctionTotalAiResult", endpoint: "/rest/court_auction_total_ai/result", method: Method::Post, body: BodyKind::Json, output: OutputKind::Auto, timeout_ms: 120000, filename: Some("court_auction_total_ai.pdf") };
pub static COURT_AUCTION_TOTAL_AI: ServiceDef = ServiceDef { name: "courtAuctionTotalAi", endpoint: "/rest/court_auction_total_ai", method: Method::Post, body: BodyKind::Json, output: OutputKind::Auto, timeout_ms: 600000, filename: Some("court_auction_total_ai.pdf") };
pub static DART_FINANCIAL_TREND: ServiceDef = ServiceDef { name: "dartFinancialTrend", endpoint: "/rest/dart_financial_trend", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static DART_OWNERSHIP: ServiceDef = ServiceDef { name: "dartOwnership", endpoint: "/rest/dart_ownership", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static DART_COMPANY_REPORT: ServiceDef = ServiceDef { name: "dartCompanyReport", endpoint: "/rest/dart_company_report", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static REGISTRY_RISK: ServiceDef = ServiceDef { name: "registryRisk", endpoint: "/rest/registry_risk", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static LEASE_SAFETY_CHECK: ServiceDef = ServiceDef { name: "leaseSafetyCheck", endpoint: "/rest/lease_safety_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 190000, filename: None };
pub static COUNTERPARTY_COMPLIANCE_REPORT: ServiceDef = ServiceDef { name: "counterpartyComplianceReport", endpoint: "/rest/counterparty_compliance_report", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 190000, filename: None };
pub static NAVER_RANK: ServiceDef = ServiceDef { name: "naverRank", endpoint: "/rest/naver_rank", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 100000, filename: None };
pub static JOB_POSTINGS: ServiceDef = ServiceDef { name: "jobPostings", endpoint: "/rest/job_postings", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 100000, filename: None };
pub static HIRING_SIGNAL: ServiceDef = ServiceDef { name: "hiringSignal", endpoint: "/rest/hiring_signal", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 115000, filename: None };
pub static USED_CAR_PRICE: ServiceDef = ServiceDef { name: "usedCarPrice", endpoint: "/rest/used_car_price", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 115000, filename: None };
pub static CAR_MARKET_TREND: ServiceDef = ServiceDef { name: "carMarketTrend", endpoint: "/rest/car_market_trend", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 115000, filename: None };
pub static APT_SCHOOL: ServiceDef = ServiceDef { name: "aptSchool", endpoint: "/rest/apt_school", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 100000, filename: None };
pub static COMMERCIAL_ZONE: ServiceDef = ServiceDef { name: "commercialZone", endpoint: "/rest/commercial_zone", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 130000, filename: None };
pub static AUCTION_INSIGHT: ServiceDef = ServiceDef { name: "auctionInsight", endpoint: "/rest/auction_insight", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 130000, filename: None };
pub static CALL_API: ServiceDef = ServiceDef { name: "callApi", endpoint: "/rest/", method: Method::Post, body: BodyKind::Json, output: OutputKind::Auto, timeout_ms: 120000, filename: Some("apick_result") };
pub static REQUEST_NHIS_PREMIUM_ARREARS_CHECK: ServiceDef = ServiceDef { name: "requestNhisPremiumArrearsCheck", endpoint: "/rest/req_nhis_premium_arrears_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_VEHICLE_STATUS_CHECK: ServiceDef = ServiceDef { name: "requestVehicleStatusCheck", endpoint: "/rest/req_vehicle_status_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_VEHICLE_COMMERCIAL_CHECK: ServiceDef = ServiceDef { name: "requestVehicleCommercialCheck", endpoint: "/rest/req_vehicle_commercial_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_VEHICLE_VIN_MATCH: ServiceDef = ServiceDef { name: "requestVehicleVinMatch", endpoint: "/rest/req_vehicle_vin_match", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_VEHICLE_INSPECTION_DUE: ServiceDef = ServiceDef { name: "requestVehicleInspectionDue", endpoint: "/rest/req_vehicle_inspection_due", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_VEHICLE_LIEN_CHECK: ServiceDef = ServiceDef { name: "requestVehicleLienCheck", endpoint: "/rest/req_vehicle_lien_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_VEHICLE_TAX_CHECK: ServiceDef = ServiceDef { name: "requestVehicleTaxCheck", endpoint: "/rest/req_vehicle_tax_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_VEHICLE_INSURANCE_CHECK: ServiceDef = ServiceDef { name: "requestVehicleInsuranceCheck", endpoint: "/rest/req_vehicle_insurance_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_VEHICLE_TUNING_CHECK: ServiceDef = ServiceDef { name: "requestVehicleTuningCheck", endpoint: "/rest/req_vehicle_tuning_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_VEHICLE_TOTAL_LOSS_CHECK: ServiceDef = ServiceDef { name: "requestVehicleTotalLossCheck", endpoint: "/rest/req_vehicle_total_loss_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_LOCAL_TAX_ARREARS_CHECK: ServiceDef = ServiceDef { name: "requestLocalTaxArrearsCheck", endpoint: "/rest/req_local_tax_arrears_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_LANDLORD_TAX_ARREARS_CHECK: ServiceDef = ServiceDef { name: "requestLandlordTaxArrearsCheck", endpoint: "/rest/req_landlord_tax_arrears_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_BUILDING_OWNER_MATCH: ServiceDef = ServiceDef { name: "requestBuildingOwnerMatch", endpoint: "/rest/req_building_owner_match", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REGISTRY_CASE_STATUS: ServiceDef = ServiceDef { name: "registryCaseStatus", endpoint: "/rest/registry_case_status", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 125000, filename: None };
pub static SANCTIONS_SCREENING: ServiceDef = ServiceDef { name: "sanctionsScreening", endpoint: "/rest/sanctions_screening", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_INTEL_POPULATION: ServiceDef = ServiceDef { name: "geoIntelPopulation", endpoint: "/rest/geo_intel_population", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_INTEL_HOUSEHOLD: ServiceDef = ServiceDef { name: "geoIntelHousehold", endpoint: "/rest/geo_intel_household", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_INTEL_COMPANY: ServiceDef = ServiceDef { name: "geoIntelCompany", endpoint: "/rest/geo_intel_company", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_INTEL_BOUNDARY: ServiceDef = ServiceDef { name: "geoIntelBoundary", endpoint: "/rest/geo_intel_boundary", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_INTEL_TRANSCOORD: ServiceDef = ServiceDef { name: "geoIntelTranscoord", endpoint: "/rest/geo_intel_transcoord", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_INTEL_REVERSE: ServiceDef = ServiceDef { name: "geoIntelReverse", endpoint: "/rest/geo_intel_reverse", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_INTEL_LIVING_POP: ServiceDef = ServiceDef { name: "geoIntelLivingPop", endpoint: "/rest/geo_intel_living_pop", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_INTEL_LIVING_POP_DISTRICT: ServiceDef = ServiceDef { name: "geoIntelLivingPopDistrict", endpoint: "/rest/geo_intel_living_pop_district", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_INTEL_EST_SALES: ServiceDef = ServiceDef { name: "geoIntelEstSales", endpoint: "/rest/geo_intel_est_sales", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_INTEL_SUBWAY_FLOW: ServiceDef = ServiceDef { name: "geoIntelSubwayFlow", endpoint: "/rest/geo_intel_subway_flow", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_DENSITY: ServiceDef = ServiceDef { name: "bizDensity", endpoint: "/rest/biz_density", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_INDUSTRY_MIX: ServiceDef = ServiceDef { name: "bizIndustryMix", endpoint: "/rest/biz_industry_mix", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_OPEN_CLOSE: ServiceDef = ServiceDef { name: "bizOpenClose", endpoint: "/rest/biz_open_close", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_COMPETITORS: ServiceDef = ServiceDef { name: "bizCompetitors", endpoint: "/rest/biz_competitors", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_VACANCY_SCAN: ServiceDef = ServiceDef { name: "bizVacancyScan", endpoint: "/rest/biz_vacancy_scan", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_STATUS_LOOKUP: ServiceDef = ServiceDef { name: "bizStatusLookup", endpoint: "/rest/biz_status_lookup", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_SURVIVAL_STATS: ServiceDef = ServiceDef { name: "bizSurvivalStats", endpoint: "/rest/biz_survival_stats", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_COMPARE: ServiceDef = ServiceDef { name: "bizCompare", endpoint: "/rest/biz_compare", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static BIZ_HEAT_GRID: ServiceDef = ServiceDef { name: "bizHeatGrid", endpoint: "/rest/biz_heat_grid", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_NEW_STORES: ServiceDef = ServiceDef { name: "bizNewStores", endpoint: "/rest/biz_new_stores", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static AUCTION_LOCATION_BRIEF: ServiceDef = ServiceDef { name: "auctionLocationBrief", endpoint: "/rest/auction_location_brief", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static BUILDING_AREA_CHECK: ServiceDef = ServiceDef { name: "buildingAreaCheck", endpoint: "/rest/building_area_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static LAND_ZONING_CHECK: ServiceDef = ServiceDef { name: "landZoningCheck", endpoint: "/rest/land_zoning_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BUILDING_SEISMIC_CHECK: ServiceDef = ServiceDef { name: "buildingSeismicCheck", endpoint: "/rest/building_seismic_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BUILDING_PARKING_ELEVATOR_CHECK: ServiceDef = ServiceDef { name: "buildingParkingElevatorCheck", endpoint: "/rest/building_parking_elevator_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static ACCOUNT_HOLDER_MATCH: ServiceDef = ServiceDef { name: "accountHolderMatch", endpoint: "/rest/account_holder_match", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BUILDING_PROFILE_AUTOFILL: ServiceDef = ServiceDef { name: "buildingProfileAutofill", endpoint: "/rest/building_profile_autofill", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_INVOICE_READY: ServiceDef = ServiceDef { name: "bizInvoiceReady", endpoint: "/rest/biz_invoice_ready", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_REGISTRY_SUMMARY: ServiceDef = ServiceDef { name: "bizRegistrySummary", endpoint: "/rest/biz_registry_summary", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_MONTHLY_SALES_ESTIMATE: ServiceDef = ServiceDef { name: "bizMonthlySalesEstimate", endpoint: "/rest/biz_monthly_sales_estimate", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static WEB_PAGE_DIFF_CHECK: ServiceDef = ServiceDef { name: "webPageDiffCheck", endpoint: "/rest/web_page_diff_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static JEONSE_RATIO_CHECK: ServiceDef = ServiceDef { name: "jeonseRatioCheck", endpoint: "/rest/jeonse_ratio_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_DENSITY_CHECK: ServiceDef = ServiceDef { name: "bizDensityCheck", endpoint: "/rest/biz_density_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static VIN_DECODE_CHECK: ServiceDef = ServiceDef { name: "vinDecodeCheck", endpoint: "/rest/vin_decode_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static TIRE_SIZE_MATCH: ServiceDef = ServiceDef { name: "tireSizeMatch", endpoint: "/rest/tire_size_match", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static WEBHOOK_SIGNATURE_VERIFY: ServiceDef = ServiceDef { name: "webhookSignatureVerify", endpoint: "/rest/webhook_signature_verify", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BUSINESS_DOC_VALID: ServiceDef = ServiceDef { name: "businessDocValid", endpoint: "/rest/business_doc_valid", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static DOC_STRUCT_READY: ServiceDef = ServiceDef { name: "docStructReady", endpoint: "/rest/doc_struct_ready", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static DOC_SCHEMA_EXTRACT: ServiceDef = ServiceDef { name: "docSchemaExtract", endpoint: "/rest/doc_schema_extract", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static CONTRACT_CLAUSE_EXTRACT: ServiceDef = ServiceDef { name: "contractClauseExtract", endpoint: "/rest/contract_clause_extract", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static TEXT_TRANSLATE: ServiceDef = ServiceDef { name: "textTranslate", endpoint: "/rest/text_translate", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static TEXT_EMBEDDING: ServiceDef = ServiceDef { name: "textEmbedding", endpoint: "/rest/text_embedding", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static APT_PRICE_TREND: ServiceDef = ServiceDef { name: "aptPriceTrend", endpoint: "/rest/apt_price_trend", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static SEOUL_POPTIME_REPORT: ServiceDef = ServiceDef { name: "seoulPoptimeReport", endpoint: "/rest/seoul_poptime_report", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static SEOUL_POP_COMPARE: ServiceDef = ServiceDef { name: "seoulPopCompare", endpoint: "/rest/seoul_pop_compare", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static SEOUL_POP_TREND: ServiceDef = ServiceDef { name: "seoulPopTrend", endpoint: "/rest/seoul_pop_trend", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_AGE_STRUCTURE: ServiceDef = ServiceDef { name: "geoAgeStructure", endpoint: "/rest/geo_age_structure", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_EXTINCTION_INDEX: ServiceDef = ServiceDef { name: "geoExtinctionIndex", endpoint: "/rest/geo_extinction_index", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static SEOUL_SUBWAY_CROWD_CHECK: ServiceDef = ServiceDef { name: "seoulSubwayCrowdCheck", endpoint: "/rest/seoul_subway_crowd_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static SEOUL_POP_EVENING_CHECK: ServiceDef = ServiceDef { name: "seoulPopEveningCheck", endpoint: "/rest/seoul_pop_evening_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_OPEN_CLOSE_CHECK: ServiceDef = ServiceDef { name: "bizOpenCloseCheck", endpoint: "/rest/biz_open_close_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_SURVIVAL_CHECK: ServiceDef = ServiceDef { name: "bizSurvivalCheck", endpoint: "/rest/biz_survival_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_VACANCY_CHECK: ServiceDef = ServiceDef { name: "bizVacancyCheck", endpoint: "/rest/biz_vacancy_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_STATUS_CHECK: ServiceDef = ServiceDef { name: "bizStatusCheck", endpoint: "/rest/biz_status_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_AREA_COMPARE: ServiceDef = ServiceDef { name: "bizAreaCompare", endpoint: "/rest/biz_area_compare", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_NEW_STORES_CHECK: ServiceDef = ServiceDef { name: "bizNewStoresCheck", endpoint: "/rest/biz_new_stores_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static TOLL_FARE: ServiceDef = ServiceDef { name: "tollFare", endpoint: "/rest/toll_fare", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static CHARGING_STATION: ServiceDef = ServiceDef { name: "chargingStation", endpoint: "/rest/charging_station", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static CORP_OUTLINE_LOOKUP: ServiceDef = ServiceDef { name: "corpOutlineLookup", endpoint: "/rest/corp_outline_lookup", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_LICENSE_LOOKUP: ServiceDef = ServiceDef { name: "bizLicenseLookup", endpoint: "/rest/biz_license_lookup", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BID_CONTRACT_LOOKUP: ServiceDef = ServiceDef { name: "bidContractLookup", endpoint: "/rest/bid_contract_lookup", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_GEO_BASIC: ServiceDef = ServiceDef { name: "ipGeoBasic", endpoint: "/rest/ip_geo_basic", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_GEO_DETAIL: ServiceDef = ServiceDef { name: "ipGeoDetail", endpoint: "/rest/ip_geo_detail", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_ASN: ServiceDef = ServiceDef { name: "ipAsn", endpoint: "/rest/ip_asn", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_ISP: ServiceDef = ServiceDef { name: "ipIsp", endpoint: "/rest/ip_isp", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_DOMAIN: ServiceDef = ServiceDef { name: "ipDomain", endpoint: "/rest/ip_domain", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_CONNECTION_TYPE: ServiceDef = ServiceDef { name: "ipConnectionType", endpoint: "/rest/ip_connection_type", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_NETWORK: ServiceDef = ServiceDef { name: "ipNetwork", endpoint: "/rest/ip_network", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_GEO_CONFIDENCE: ServiceDef = ServiceDef { name: "ipGeoConfidence", endpoint: "/rest/ip_geo_confidence", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_EU_CHECK: ServiceDef = ServiceDef { name: "ipEuCheck", endpoint: "/rest/ip_eu_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_COMPANY: ServiceDef = ServiceDef { name: "ipCompany", endpoint: "/rest/ip_company", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_VPN_CHECK: ServiceDef = ServiceDef { name: "ipVpnCheck", endpoint: "/rest/ip_vpn_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_PROXY_CHECK: ServiceDef = ServiceDef { name: "ipProxyCheck", endpoint: "/rest/ip_proxy_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_HOSTING_CHECK: ServiceDef = ServiceDef { name: "ipHostingCheck", endpoint: "/rest/ip_hosting_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_TOR_CHECK: ServiceDef = ServiceDef { name: "ipTorCheck", endpoint: "/rest/ip_tor_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_ANONYMOUS: ServiceDef = ServiceDef { name: "ipAnonymous", endpoint: "/rest/ip_anonymous", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_RISK_SCORE: ServiceDef = ServiceDef { name: "ipRiskScore", endpoint: "/rest/ip_risk_score", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_REGION_POLICY: ServiceDef = ServiceDef { name: "ipRegionPolicy", endpoint: "/rest/ip_region_policy", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_BOT_LIKELIHOOD: ServiceDef = ServiceDef { name: "ipBotLikelihood", endpoint: "/rest/ip_bot_likelihood", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IP_GEO_BATCH: ServiceDef = ServiceDef { name: "ipGeoBatch", endpoint: "/rest/ip_geo_batch", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 65000, filename: None };
pub static IMAGE_QUOTE: ServiceDef = ServiceDef { name: "imageQuote", endpoint: "/rest/image-generation/quote", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static DOC_STRUCT: ServiceDef = ServiceDef { name: "docStruct", endpoint: "/rest/doc_struct", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 185000, filename: None };
pub static TRANSFER1WON: ServiceDef = ServiceDef { name: "transfer1won", endpoint: "/rest/transfer_1won", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 65000, filename: None };
pub static ACCOUNT_REALNAME: ServiceDef = ServiceDef { name: "accountRealname", endpoint: "/rest/account_realname", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 65000, filename: None };
pub static BANK_CODE: ServiceDef = ServiceDef { name: "bankCode", endpoint: "/rest/bank_code", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static SEOMIN_LOAN_PRODUCTS: ServiceDef = ServiceDef { name: "seominLoanProducts", endpoint: "/rest/seomin_loan_products", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static FUND_PRODUCTS: ServiceDef = ServiceDef { name: "fundProducts", endpoint: "/rest/fund_products", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static DISCLOSURE_INFO: ServiceDef = ServiceDef { name: "disclosureInfo", endpoint: "/rest/disclosure_info", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static STOCK_ISSUANCE: ServiceDef = ServiceDef { name: "stockIssuance", endpoint: "/rest/stock_issuance", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static GOVERNANCE_DISCLOSURE: ServiceDef = ServiceDef { name: "governanceDisclosure", endpoint: "/rest/governance_disclosure", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static MARKET_OTHER_DISCLOSURE: ServiceDef = ServiceDef { name: "marketOtherDisclosure", endpoint: "/rest/market_other_disclosure", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static RETIREMENT_PENSION_PRODUCTS: ServiceDef = ServiceDef { name: "retirementPensionProducts", endpoint: "/rest/retirement_pension_products", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static VARIABLE_INSURANCE_PRODUCTS: ServiceDef = ServiceDef { name: "variableInsuranceProducts", endpoint: "/rest/variable_insurance_products", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static MARKET_STATISTICS: ServiceDef = ServiceDef { name: "marketStatistics", endpoint: "/rest/market_statistics", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static DERIVATIVE_STATISTICS: ServiceDef = ServiceDef { name: "derivativeStatistics", endpoint: "/rest/derivative_statistics", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static TRADE_FX_RATE: ServiceDef = ServiceDef { name: "tradeFxRate", endpoint: "/rest/trade_fx_rate", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static RENT_LOAN_RATE: ServiceDef = ServiceDef { name: "rentLoanRate", endpoint: "/rest/rent_loan_rate", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static RENT_LOAN_RATE_BY_SEGMENT: ServiceDef = ServiceDef { name: "rentLoanRateBySegment", endpoint: "/rest/rent_loan_rate_by_segment", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static U_LOAN_RATE: ServiceDef = ServiceDef { name: "uLoanRate", endpoint: "/rest/u_loan_rate", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static MORTGAGE_SALES_BY_REGION: ServiceDef = ServiceDef { name: "mortgageSalesByRegion", endpoint: "/rest/mortgage_sales_by_region", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static CORP_FINANCIAL_STATEMENTS: ServiceDef = ServiceDef { name: "corpFinancialStatements", endpoint: "/rest/corp_financial_statements", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 60000, filename: None };
pub static LOAN_INTEREST_RATE: ServiceDef = ServiceDef { name: "loanInterestRate", endpoint: "/rest/loan_interest_rate", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static INTL_INTEREST_RATE: ServiceDef = ServiceDef { name: "intlInterestRate", endpoint: "/rest/intl_interest_rate", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IDENTI_CARD1: ServiceDef = ServiceDef { name: "identiCard1", endpoint: "/rest/identi_card/1", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 55000, filename: None };
pub static IDENTI_CARD2: ServiceDef = ServiceDef { name: "identiCard2", endpoint: "/rest/identi_card/2", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 55000, filename: None };
pub static IDENTI_CARD3: ServiceDef = ServiceDef { name: "identiCard3", endpoint: "/rest/identi_card/3", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 55000, filename: None };
pub static IDENTI_CARD4: ServiceDef = ServiceDef { name: "identiCard4", endpoint: "/rest/identi_card/4", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 55000, filename: None };
pub static IDENTI_CARD5: ServiceDef = ServiceDef { name: "identiCard5", endpoint: "/rest/identi_card/5", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 55000, filename: None };
pub static IDENTI_CARD_IMAGE1: ServiceDef = ServiceDef { name: "identiCardImage1", endpoint: "/rest/identi_card_image/1", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 65000, filename: None };
pub static IDENTI_CARD_IMAGE2: ServiceDef = ServiceDef { name: "identiCardImage2", endpoint: "/rest/identi_card_image/2", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 65000, filename: None };
pub static IDENTI_CARD_IMAGE3: ServiceDef = ServiceDef { name: "identiCardImage3", endpoint: "/rest/identi_card_image/3", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 65000, filename: None };
pub static IDENTI_CARD_IMAGE4: ServiceDef = ServiceDef { name: "identiCardImage4", endpoint: "/rest/identi_card_image/4", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 65000, filename: None };
pub static IDENTI_CARD_IMAGE5: ServiceDef = ServiceDef { name: "identiCardImage5", endpoint: "/rest/identi_card_image/5", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 65000, filename: None };
pub static NAME_RRN_AUTH: ServiceDef = ServiceDef { name: "nameRrnAuth", endpoint: "/rest/name_rrn_auth", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 50000, filename: None };
pub static PAYMENT_CARD_OCR: ServiceDef = ServiceDef { name: "paymentCardOcr", endpoint: "/rest/payment_card_ocr", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static OCR_IDENTI1: ServiceDef = ServiceDef { name: "ocrIdenti1", endpoint: "/rest/ocr_identi1", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static OCR_IDENTI2: ServiceDef = ServiceDef { name: "ocrIdenti2", endpoint: "/rest/ocr_identi2", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static OCR_IDENTI3: ServiceDef = ServiceDef { name: "ocrIdenti3", endpoint: "/rest/ocr_identi3", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static OCR_IDENTI4: ServiceDef = ServiceDef { name: "ocrIdenti4", endpoint: "/rest/ocr_identi4", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static OCR_IDENTI5: ServiceDef = ServiceDef { name: "ocrIdenti5", endpoint: "/rest/ocr_identi5", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static LAND_RT_PRICE: ServiceDef = ServiceDef { name: "landRtPrice", endpoint: "/rest/land_rt_price", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 80000, filename: None };
pub static REQUEST_PCCC: ServiceDef = ServiceDef { name: "requestPccc", endpoint: "/rest/req_pccc", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GET_CAR_FLOODING: ServiceDef = ServiceDef { name: "getCarFlooding", endpoint: "/rest/get_car_flooding", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GET_CAR_SCRAP: ServiceDef = ServiceDef { name: "getCarScrap", endpoint: "/rest/get_car_scrap", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static VEHICLE_PARTS: ServiceDef = ServiceDef { name: "vehicleParts", endpoint: "/rest/vehicle_parts", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static VEHICLE_PART: ServiceDef = ServiceDef { name: "vehiclePart", endpoint: "/rest/vehicle_part", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static VEHICLE_PART_FIT: ServiceDef = ServiceDef { name: "vehiclePartFit", endpoint: "/rest/vehicle_part_fit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static EMAIL_RISK_BATCH: ServiceDef = ServiceDef { name: "emailRiskBatch", endpoint: "/rest/email_risk_batch", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static CHECK_SPAM_NUMBER: ServiceDef = ServiceDef { name: "checkSpamNumber", endpoint: "/rest/check_spam_number", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static INFO: ServiceDef = ServiceDef { name: "info", endpoint: "/rest/info", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 55000, filename: None };
pub static DEBARRED_COMPANY: ServiceDef = ServiceDef { name: "debarredCompany", endpoint: "/rest/debarred_company", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static LAND_INFO: ServiceDef = ServiceDef { name: "landInfo", endpoint: "/rest/land_info", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static TAX_CERT_VERIFY: ServiceDef = ServiceDef { name: "taxCertVerify", endpoint: "/rest/tax_cert_verify", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static TAX_INVOICE_THIRD_PARTY_CHECK: ServiceDef = ServiceDef { name: "taxInvoiceThirdPartyCheck", endpoint: "/rest/tax_invoice_third_party_check", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static STD_PRICE_COMMERCIAL: ServiceDef = ServiceDef { name: "stdPriceCommercial", endpoint: "/rest/std_price_commercial", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BUILDING_STD_VALUE: ServiceDef = ServiceDef { name: "buildingStdValue", endpoint: "/rest/building_std_value", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 65000, filename: None };
pub static HOUSE_MARKET_VALUE: ServiceDef = ServiceDef { name: "houseMarketValue", endpoint: "/rest/house_market_value", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static PROPERTY_TRADE_CASES: ServiceDef = ServiceDef { name: "propertyTradeCases", endpoint: "/rest/property_trade_cases", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_SITE_SCORE: ServiceDef = ServiceDef { name: "geoSiteScore", endpoint: "/rest/geo_site_score", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static GEO_ADDRESS_CLEANUP: ServiceDef = ServiceDef { name: "geoAddressCleanup", endpoint: "/rest/geo_address_cleanup", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_BUILDING_REGISTER: ServiceDef = ServiceDef { name: "requestBuildingRegister", endpoint: "/rest/req_building_register", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_CASH_RECEIPT_ISSUE: ServiceDef = ServiceDef { name: "requestCashReceiptIssue", endpoint: "/rest/req_cash_receipt_issue", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_CASH_RECEIPT_CANCEL: ServiceDef = ServiceDef { name: "requestCashReceiptCancel", endpoint: "/rest/req_cash_receipt_cancel", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_CASH_RECEIPT_AMEND: ServiceDef = ServiceDef { name: "requestCashReceiptAmend", endpoint: "/rest/req_cash_receipt_amend", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_CASH_RECEIPT_LIST: ServiceDef = ServiceDef { name: "requestCashReceiptList", endpoint: "/rest/req_cash_receipt_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_INCOME_BY_PAYER: ServiceDef = ServiceDef { name: "requestIncomeByPayer", endpoint: "/rest/req_income_by_payer", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_INCOME_DATA_CHECK: ServiceDef = ServiceDef { name: "requestIncomeDataCheck", endpoint: "/rest/req_income_data_check", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_TAX_PAYMENT_HISTORY: ServiceDef = ServiceDef { name: "requestTaxPaymentHistory", endpoint: "/rest/req_tax_payment_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KB_ACCOUNT_LIST: ServiceDef = ServiceDef { name: "requestKbAccountList", endpoint: "/rest/req_kb_account_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KB_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestKbTransactionHistory", endpoint: "/rest/req_kb_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KB_BIZ_ACCOUNT_LIST: ServiceDef = ServiceDef { name: "requestKbBizAccountList", endpoint: "/rest/req_kb_biz_account_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KB_BIZ_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestKbBizTransactionHistory", endpoint: "/rest/req_kb_biz_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_ACCOUNT_LIST: ServiceDef = ServiceDef { name: "requestIbkAccountList", endpoint: "/rest/req_ibk_account_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestIbkTransactionHistory", endpoint: "/rest/req_ibk_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BIZ_ACCOUNT_LIST: ServiceDef = ServiceDef { name: "requestIbkBizAccountList", endpoint: "/rest/req_ibk_biz_account_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BIZ_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestIbkBizTransactionHistory", endpoint: "/rest/req_ibk_biz_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANA_ACCOUNT_LIST: ServiceDef = ServiceDef { name: "requestHanaAccountList", endpoint: "/rest/req_hana_account_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANA_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestHanaTransactionHistory", endpoint: "/rest/req_hana_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANA_BIZ_ACCOUNT_LIST: ServiceDef = ServiceDef { name: "requestHanaBizAccountList", endpoint: "/rest/req_hana_biz_account_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANA_BIZ_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestHanaBizTransactionHistory", endpoint: "/rest/req_hana_biz_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NH_ACCOUNT_LIST: ServiceDef = ServiceDef { name: "requestNhAccountList", endpoint: "/rest/req_nh_account_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NH_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestNhTransactionHistory", endpoint: "/rest/req_nh_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KB_ACCOUNT_DETAIL: ServiceDef = ServiceDef { name: "requestKbAccountDetail", endpoint: "/rest/req_kb_account_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KB_BIZ_ACCOUNT_DETAIL: ServiceDef = ServiceDef { name: "requestKbBizAccountDetail", endpoint: "/rest/req_kb_biz_account_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_ACCOUNT_DETAIL: ServiceDef = ServiceDef { name: "requestIbkAccountDetail", endpoint: "/rest/req_ibk_account_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BIZ_ACCOUNT_DETAIL: ServiceDef = ServiceDef { name: "requestIbkBizAccountDetail", endpoint: "/rest/req_ibk_biz_account_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANA_ACCOUNT_DETAIL: ServiceDef = ServiceDef { name: "requestHanaAccountDetail", endpoint: "/rest/req_hana_account_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANA_BIZ_ACCOUNT_DETAIL: ServiceDef = ServiceDef { name: "requestHanaBizAccountDetail", endpoint: "/rest/req_hana_biz_account_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NH_ACCOUNT_DETAIL: ServiceDef = ServiceDef { name: "requestNhAccountDetail", endpoint: "/rest/req_nh_account_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KB_TRANSFER_LIMIT: ServiceDef = ServiceDef { name: "requestKbTransferLimit", endpoint: "/rest/req_kb_transfer_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KB_BIZ_TRANSFER_LIMIT: ServiceDef = ServiceDef { name: "requestKbBizTransferLimit", endpoint: "/rest/req_kb_biz_transfer_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_TRANSFER_LIMIT: ServiceDef = ServiceDef { name: "requestIbkTransferLimit", endpoint: "/rest/req_ibk_transfer_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BIZ_TRANSFER_LIMIT: ServiceDef = ServiceDef { name: "requestIbkBizTransferLimit", endpoint: "/rest/req_ibk_biz_transfer_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANA_TRANSFER_LIMIT: ServiceDef = ServiceDef { name: "requestHanaTransferLimit", endpoint: "/rest/req_hana_transfer_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANA_BIZ_TRANSFER_LIMIT: ServiceDef = ServiceDef { name: "requestHanaBizTransferLimit", endpoint: "/rest/req_hana_biz_transfer_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NH_TRANSFER_LIMIT: ServiceDef = ServiceDef { name: "requestNhTransferLimit", endpoint: "/rest/req_nh_transfer_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KB_PASSBOOK_COPY: ServiceDef = ServiceDef { name: "requestKbPassbookCopy", endpoint: "/rest/req_kb_passbook_copy", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KB_BIZ_PASSBOOK_COPY: ServiceDef = ServiceDef { name: "requestKbBizPassbookCopy", endpoint: "/rest/req_kb_biz_passbook_copy", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_PASSBOOK_COPY: ServiceDef = ServiceDef { name: "requestIbkPassbookCopy", endpoint: "/rest/req_ibk_passbook_copy", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BIZ_PASSBOOK_COPY: ServiceDef = ServiceDef { name: "requestIbkBizPassbookCopy", endpoint: "/rest/req_ibk_biz_passbook_copy", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANA_PASSBOOK_COPY: ServiceDef = ServiceDef { name: "requestHanaPassbookCopy", endpoint: "/rest/req_hana_passbook_copy", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANA_BIZ_PASSBOOK_COPY: ServiceDef = ServiceDef { name: "requestHanaBizPassbookCopy", endpoint: "/rest/req_hana_biz_passbook_copy", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NH_PASSBOOK_COPY: ServiceDef = ServiceDef { name: "requestNhPassbookCopy", endpoint: "/rest/req_nh_passbook_copy", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KB_BANK_BUNDLE: ServiceDef = ServiceDef { name: "requestKbBankBundle", endpoint: "/rest/req_kb_bank_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KB_BIZ_BANK_BUNDLE: ServiceDef = ServiceDef { name: "requestKbBizBankBundle", endpoint: "/rest/req_kb_biz_bank_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BANK_BUNDLE: ServiceDef = ServiceDef { name: "requestIbkBankBundle", endpoint: "/rest/req_ibk_bank_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BIZ_BANK_BUNDLE: ServiceDef = ServiceDef { name: "requestIbkBizBankBundle", endpoint: "/rest/req_ibk_biz_bank_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANA_BANK_BUNDLE: ServiceDef = ServiceDef { name: "requestHanaBankBundle", endpoint: "/rest/req_hana_bank_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANA_BIZ_BANK_BUNDLE: ServiceDef = ServiceDef { name: "requestHanaBizBankBundle", endpoint: "/rest/req_hana_biz_bank_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHAN_BIZ_ACCOUNT_LIST: ServiceDef = ServiceDef { name: "requestShinhanBizAccountList", endpoint: "/rest/req_shinhan_biz_account_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHAN_BIZ_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestShinhanBizTransactionHistory", endpoint: "/rest/req_shinhan_biz_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHAN_BIZ_ACCOUNT_DETAIL: ServiceDef = ServiceDef { name: "requestShinhanBizAccountDetail", endpoint: "/rest/req_shinhan_biz_account_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHAN_BIZ_PASSBOOK_COPY: ServiceDef = ServiceDef { name: "requestShinhanBizPassbookCopy", endpoint: "/rest/req_shinhan_biz_passbook_copy", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHAN_BIZ_BANK_BUNDLE: ServiceDef = ServiceDef { name: "requestShinhanBizBankBundle", endpoint: "/rest/req_shinhan_biz_bank_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NH_BANK_BUNDLE: ServiceDef = ServiceDef { name: "requestNhBankBundle", endpoint: "/rest/req_nh_bank_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHAN_BIZ_TRANSFER_LIMIT: ServiceDef = ServiceDef { name: "requestShinhanBizTransferLimit", endpoint: "/rest/req_shinhan_biz_transfer_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORI_BIZ_TRANSFER_LIMIT: ServiceDef = ServiceDef { name: "requestWooriBizTransferLimit", endpoint: "/rest/req_woori_biz_transfer_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NH_BIZ_TRANSFER_LIMIT: ServiceDef = ServiceDef { name: "requestNhBizTransferLimit", endpoint: "/rest/req_nh_biz_transfer_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_BCCARD_BIZ_CARD_LIMIT: ServiceDef = ServiceDef { name: "requestBccardBizCardLimit", endpoint: "/rest/req_bccard_biz_card_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHANCARD_BIZ_CARD_LIMIT: ServiceDef = ServiceDef { name: "requestShinhancardBizCardLimit", endpoint: "/rest/req_shinhancard_biz_card_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANACARD_BIZ_CARD_LIMIT: ServiceDef = ServiceDef { name: "requestHanacardBizCardLimit", endpoint: "/rest/req_hanacard_biz_card_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANA_BIZ_CARD_LIMIT: ServiceDef = ServiceDef { name: "requestHanaBizCardLimit", endpoint: "/rest/req_hana_biz_card_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORI_BIZ_CARD_LIMIT: ServiceDef = ServiceDef { name: "requestWooriBizCardLimit", endpoint: "/rest/req_woori_biz_card_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHAN_BIZ_CARD_LIMIT: ServiceDef = ServiceDef { name: "requestShinhanBizCardLimit", endpoint: "/rest/req_shinhan_biz_card_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_LOTTECARD_BIZ_CARD_LIST: ServiceDef = ServiceDef { name: "requestLottecardBizCardList", endpoint: "/rest/req_lottecard_biz_card_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_LOTTECARD_BIZ_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestLottecardBizTransactionHistory", endpoint: "/rest/req_lottecard_biz_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_LOTTECARD_BIZ_CARD_LIMIT: ServiceDef = ServiceDef { name: "requestLottecardBizCardLimit", endpoint: "/rest/req_lottecard_biz_card_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SAMSUNGCARD_BIZ_CARD_LIST: ServiceDef = ServiceDef { name: "requestSamsungcardBizCardList", endpoint: "/rest/req_samsungcard_biz_card_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SAMSUNGCARD_BIZ_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestSamsungcardBizTransactionHistory", endpoint: "/rest/req_samsungcard_biz_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SAMSUNGCARD_BIZ_CARD_LIMIT: ServiceDef = ServiceDef { name: "requestSamsungcardBizCardLimit", endpoint: "/rest/req_samsungcard_biz_card_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORICARD_BIZ_CARD_LIST: ServiceDef = ServiceDef { name: "requestWooricardBizCardList", endpoint: "/rest/req_wooricard_biz_card_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORICARD_BIZ_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestWooricardBizTransactionHistory", endpoint: "/rest/req_wooricard_biz_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORICARD_BIZ_CARD_LIMIT: ServiceDef = ServiceDef { name: "requestWooricardBizCardLimit", endpoint: "/rest/req_wooricard_biz_card_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NHCARD_BIZ_CARD_LIST: ServiceDef = ServiceDef { name: "requestNhcardBizCardList", endpoint: "/rest/req_nhcard_biz_card_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NHCARD_BIZ_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestNhcardBizTransactionHistory", endpoint: "/rest/req_nhcard_biz_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NHCARD_BIZ_CARD_LIMIT: ServiceDef = ServiceDef { name: "requestNhcardBizCardLimit", endpoint: "/rest/req_nhcard_biz_card_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HYUNDAICARD_BIZ_CARD_LIST: ServiceDef = ServiceDef { name: "requestHyundaicardBizCardList", endpoint: "/rest/req_hyundaicard_biz_card_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HYUNDAICARD_BIZ_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestHyundaicardBizTransactionHistory", endpoint: "/rest/req_hyundaicard_biz_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HYUNDAICARD_BIZ_CARD_LIMIT: ServiceDef = ServiceDef { name: "requestHyundaicardBizCardLimit", endpoint: "/rest/req_hyundaicard_biz_card_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORI_BIZ_ACCOUNT_LIST: ServiceDef = ServiceDef { name: "requestWooriBizAccountList", endpoint: "/rest/req_woori_biz_account_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORI_BIZ_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestWooriBizTransactionHistory", endpoint: "/rest/req_woori_biz_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORI_BIZ_ACCOUNT_DETAIL: ServiceDef = ServiceDef { name: "requestWooriBizAccountDetail", endpoint: "/rest/req_woori_biz_account_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NH_BIZ_ACCOUNT_LIST: ServiceDef = ServiceDef { name: "requestNhBizAccountList", endpoint: "/rest/req_nh_biz_account_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NH_BIZ_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestNhBizTransactionHistory", endpoint: "/rest/req_nh_biz_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KBCARD_BIZ_CARD_LIST: ServiceDef = ServiceDef { name: "requestKbcardBizCardList", endpoint: "/rest/req_kbcard_biz_card_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KBCARD_BIZ_CARD_LIMIT: ServiceDef = ServiceDef { name: "requestKbcardBizCardLimit", endpoint: "/rest/req_kbcard_biz_card_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KBCARD_BIZ_CARD_DETAIL: ServiceDef = ServiceDef { name: "requestKbcardBizCardDetail", endpoint: "/rest/req_kbcard_biz_card_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KBCARD_BIZ_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestKbcardBizTransactionHistory", endpoint: "/rest/req_kbcard_biz_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KBCARD_BIZ_TRANSACTION_DETAIL: ServiceDef = ServiceDef { name: "requestKbcardBizTransactionDetail", endpoint: "/rest/req_kbcard_biz_transaction_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KBCARD_BIZ_STATEMENT: ServiceDef = ServiceDef { name: "requestKbcardBizStatement", endpoint: "/rest/req_kbcard_biz_statement", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KBCARD_BIZ_NEXT_PAYMENT: ServiceDef = ServiceDef { name: "requestKbcardBizNextPayment", endpoint: "/rest/req_kbcard_biz_next_payment", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KBCARD_BIZ_OVERDUE: ServiceDef = ServiceDef { name: "requestKbcardBizOverdue", endpoint: "/rest/req_kbcard_biz_overdue", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KBCARD_BIZ_MONTHLY_USAGE: ServiceDef = ServiceDef { name: "requestKbcardBizMonthlyUsage", endpoint: "/rest/req_kbcard_biz_monthly_usage", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_KBCARD_BIZ_SLIP_HISTORY: ServiceDef = ServiceDef { name: "requestKbcardBizSlipHistory", endpoint: "/rest/req_kbcard_biz_slip_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANACARD_BIZ_STATEMENT: ServiceDef = ServiceDef { name: "requestHanacardBizStatement", endpoint: "/rest/req_hanacard_biz_statement", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANACARD_BIZ_NEXT_PAYMENT: ServiceDef = ServiceDef { name: "requestHanacardBizNextPayment", endpoint: "/rest/req_hanacard_biz_next_payment", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANACARD_BIZ_OVERDUE: ServiceDef = ServiceDef { name: "requestHanacardBizOverdue", endpoint: "/rest/req_hanacard_biz_overdue", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANACARD_BIZ_MONTHLY_USAGE: ServiceDef = ServiceDef { name: "requestHanacardBizMonthlyUsage", endpoint: "/rest/req_hanacard_biz_monthly_usage", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANACARD_BIZ_SLIP_HISTORY: ServiceDef = ServiceDef { name: "requestHanacardBizSlipHistory", endpoint: "/rest/req_hanacard_biz_slip_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHANCARD_BIZ_STATEMENT: ServiceDef = ServiceDef { name: "requestShinhancardBizStatement", endpoint: "/rest/req_shinhancard_biz_statement", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHANCARD_BIZ_NEXT_PAYMENT: ServiceDef = ServiceDef { name: "requestShinhancardBizNextPayment", endpoint: "/rest/req_shinhancard_biz_next_payment", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHANCARD_BIZ_OVERDUE: ServiceDef = ServiceDef { name: "requestShinhancardBizOverdue", endpoint: "/rest/req_shinhancard_biz_overdue", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHANCARD_BIZ_MONTHLY_USAGE: ServiceDef = ServiceDef { name: "requestShinhancardBizMonthlyUsage", endpoint: "/rest/req_shinhancard_biz_monthly_usage", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHANCARD_BIZ_SLIP_HISTORY: ServiceDef = ServiceDef { name: "requestShinhancardBizSlipHistory", endpoint: "/rest/req_shinhancard_biz_slip_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_LOTTECARD_BIZ_STATEMENT: ServiceDef = ServiceDef { name: "requestLottecardBizStatement", endpoint: "/rest/req_lottecard_biz_statement", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_LOTTECARD_BIZ_NEXT_PAYMENT: ServiceDef = ServiceDef { name: "requestLottecardBizNextPayment", endpoint: "/rest/req_lottecard_biz_next_payment", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_LOTTECARD_BIZ_OVERDUE: ServiceDef = ServiceDef { name: "requestLottecardBizOverdue", endpoint: "/rest/req_lottecard_biz_overdue", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_LOTTECARD_BIZ_MONTHLY_USAGE: ServiceDef = ServiceDef { name: "requestLottecardBizMonthlyUsage", endpoint: "/rest/req_lottecard_biz_monthly_usage", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_LOTTECARD_BIZ_SLIP_HISTORY: ServiceDef = ServiceDef { name: "requestLottecardBizSlipHistory", endpoint: "/rest/req_lottecard_biz_slip_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORICARD_BIZ_STATEMENT: ServiceDef = ServiceDef { name: "requestWooricardBizStatement", endpoint: "/rest/req_wooricard_biz_statement", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORICARD_BIZ_NEXT_PAYMENT: ServiceDef = ServiceDef { name: "requestWooricardBizNextPayment", endpoint: "/rest/req_wooricard_biz_next_payment", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORICARD_BIZ_OVERDUE: ServiceDef = ServiceDef { name: "requestWooricardBizOverdue", endpoint: "/rest/req_wooricard_biz_overdue", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORICARD_BIZ_MONTHLY_USAGE: ServiceDef = ServiceDef { name: "requestWooricardBizMonthlyUsage", endpoint: "/rest/req_wooricard_biz_monthly_usage", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORICARD_BIZ_SLIP_HISTORY: ServiceDef = ServiceDef { name: "requestWooricardBizSlipHistory", endpoint: "/rest/req_wooricard_biz_slip_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NHCARD_BIZ_STATEMENT: ServiceDef = ServiceDef { name: "requestNhcardBizStatement", endpoint: "/rest/req_nhcard_biz_statement", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NHCARD_BIZ_NEXT_PAYMENT: ServiceDef = ServiceDef { name: "requestNhcardBizNextPayment", endpoint: "/rest/req_nhcard_biz_next_payment", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NHCARD_BIZ_OVERDUE: ServiceDef = ServiceDef { name: "requestNhcardBizOverdue", endpoint: "/rest/req_nhcard_biz_overdue", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NHCARD_BIZ_MONTHLY_USAGE: ServiceDef = ServiceDef { name: "requestNhcardBizMonthlyUsage", endpoint: "/rest/req_nhcard_biz_monthly_usage", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NHCARD_BIZ_SLIP_HISTORY: ServiceDef = ServiceDef { name: "requestNhcardBizSlipHistory", endpoint: "/rest/req_nhcard_biz_slip_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANACARD_BIZ_TRANSACTION_DETAIL: ServiceDef = ServiceDef { name: "requestHanacardBizTransactionDetail", endpoint: "/rest/req_hanacard_biz_transaction_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHANCARD_BIZ_TRANSACTION_DETAIL: ServiceDef = ServiceDef { name: "requestShinhancardBizTransactionDetail", endpoint: "/rest/req_shinhancard_biz_transaction_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_LOTTECARD_BIZ_TRANSACTION_DETAIL: ServiceDef = ServiceDef { name: "requestLottecardBizTransactionDetail", endpoint: "/rest/req_lottecard_biz_transaction_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORICARD_BIZ_TRANSACTION_DETAIL: ServiceDef = ServiceDef { name: "requestWooricardBizTransactionDetail", endpoint: "/rest/req_wooricard_biz_transaction_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NHCARD_BIZ_TRANSACTION_DETAIL: ServiceDef = ServiceDef { name: "requestNhcardBizTransactionDetail", endpoint: "/rest/req_nhcard_biz_transaction_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_BCCARD_BIZ_TRANSACTION_DETAIL: ServiceDef = ServiceDef { name: "requestBccardBizTransactionDetail", endpoint: "/rest/req_bccard_biz_transaction_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WETAX_HISTORY: ServiceDef = ServiceDef { name: "requestWetaxHistory", endpoint: "/rest/req_wetax_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NH_BIZ_ACCOUNT_DETAIL: ServiceDef = ServiceDef { name: "requestNhBizAccountDetail", endpoint: "/rest/req_nh_biz_account_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NH_BIZ_PASSBOOK_COPY: ServiceDef = ServiceDef { name: "requestNhBizPassbookCopy", endpoint: "/rest/req_nh_biz_passbook_copy", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORI_BIZ_PASSBOOK_COPY: ServiceDef = ServiceDef { name: "requestWooriBizPassbookCopy", endpoint: "/rest/req_woori_biz_passbook_copy", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NH_BIZ_FOREIGN_ACCOUNT_LIST: ServiceDef = ServiceDef { name: "requestNhBizForeignAccountList", endpoint: "/rest/req_nh_biz_foreign_account_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NH_BIZ_LOAN_ACCOUNT_LIST: ServiceDef = ServiceDef { name: "requestNhBizLoanAccountList", endpoint: "/rest/req_nh_biz_loan_account_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORI_BIZ_FOREIGN_ACCOUNT_LIST: ServiceDef = ServiceDef { name: "requestWooriBizForeignAccountList", endpoint: "/rest/req_woori_biz_foreign_account_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORI_BIZ_LOAN_ACCOUNT_LIST: ServiceDef = ServiceDef { name: "requestWooriBizLoanAccountList", endpoint: "/rest/req_woori_biz_loan_account_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_NH_BIZ_BANK_BUNDLE: ServiceDef = ServiceDef { name: "requestNhBizBankBundle", endpoint: "/rest/req_nh_biz_bank_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORI_BIZ_BANK_BUNDLE: ServiceDef = ServiceDef { name: "requestWooriBizBankBundle", endpoint: "/rest/req_woori_biz_bank_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_BCCARD_BIZ_CARD_LIST: ServiceDef = ServiceDef { name: "requestBccardBizCardList", endpoint: "/rest/req_bccard_biz_card_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_BCCARD_BIZ_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestBccardBizTransactionHistory", endpoint: "/rest/req_bccard_biz_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHANCARD_BIZ_CARD_LIST: ServiceDef = ServiceDef { name: "requestShinhancardBizCardList", endpoint: "/rest/req_shinhancard_biz_card_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHANCARD_BIZ_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestShinhancardBizTransactionHistory", endpoint: "/rest/req_shinhancard_biz_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_CORPORATE_LOAN_CHECK: ServiceDef = ServiceDef { name: "requestPkgCorporateLoanCheck", endpoint: "/rest/req_pkg_corporate_loan_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_PHONE_SALE_CHECK: ServiceDef = ServiceDef { name: "requestPkgPhoneSaleCheck", endpoint: "/rest/req_pkg_phone_sale_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_PHONE_RECYCLE_CHECK: ServiceDef = ServiceDef { name: "requestPkgPhoneRecycleCheck", endpoint: "/rest/req_pkg_phone_recycle_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_RENTAL_CUSTOMER_CHECK: ServiceDef = ServiceDef { name: "requestPkgRentalCustomerCheck", endpoint: "/rest/req_pkg_rental_customer_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_RENTAL_INSTALL_CHECK: ServiceDef = ServiceDef { name: "requestPkgRentalInstallCheck", endpoint: "/rest/req_pkg_rental_install_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_SELLER_ONBOARDING_CHECK: ServiceDef = ServiceDef { name: "requestPkgSellerOnboardingCheck", endpoint: "/rest/req_pkg_seller_onboarding_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PKG_RENTAL_BIZ_CHECK: ServiceDef = ServiceDef { name: "requestPkgRentalBizCheck", endpoint: "/rest/req_pkg_rental_biz_check", method: Method::Post, body: BodyKind::Json, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static SCOURT_CASE: ServiceDef = ServiceDef { name: "scourtCase", endpoint: "/rest/scourt_case", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 65000, filename: None };
pub static REQUEST_HANA_BIZ_CARD_LIST: ServiceDef = ServiceDef { name: "requestHanaBizCardList", endpoint: "/rest/req_hana_biz_card_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANA_BIZ_CARD_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestHanaBizCardTransactionHistory", endpoint: "/rest/req_hana_biz_card_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANACARD_BIZ_CARD_LIST: ServiceDef = ServiceDef { name: "requestHanacardBizCardList", endpoint: "/rest/req_hanacard_biz_card_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HANACARD_BIZ_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestHanacardBizTransactionHistory", endpoint: "/rest/req_hanacard_biz_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHAN_BIZ_CARD_LIST: ServiceDef = ServiceDef { name: "requestShinhanBizCardList", endpoint: "/rest/req_shinhan_biz_card_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_SHINHAN_BIZ_CARD_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestShinhanBizCardTransactionHistory", endpoint: "/rest/req_shinhan_biz_card_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_WOORI_BIZ_CARD_LIST: ServiceDef = ServiceDef { name: "requestWooriBizCardList", endpoint: "/rest/req_woori_biz_card_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BIZ_CARD_LIST: ServiceDef = ServiceDef { name: "requestIbkBizCardList", endpoint: "/rest/req_ibk_biz_card_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BIZ_CARD_LIMIT: ServiceDef = ServiceDef { name: "requestIbkBizCardLimit", endpoint: "/rest/req_ibk_biz_card_limit", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BIZ_CARD_TRANSACTION_HISTORY: ServiceDef = ServiceDef { name: "requestIbkBizCardTransactionHistory", endpoint: "/rest/req_ibk_biz_card_transaction_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BIZ_CARD_TRANSACTION_DETAIL: ServiceDef = ServiceDef { name: "requestIbkBizCardTransactionDetail", endpoint: "/rest/req_ibk_biz_card_transaction_detail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BIZ_MONTHLY_USAGE: ServiceDef = ServiceDef { name: "requestIbkBizMonthlyUsage", endpoint: "/rest/req_ibk_biz_monthly_usage", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BIZ_NEXT_PAYMENT: ServiceDef = ServiceDef { name: "requestIbkBizNextPayment", endpoint: "/rest/req_ibk_biz_next_payment", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BIZ_STATEMENT: ServiceDef = ServiceDef { name: "requestIbkBizStatement", endpoint: "/rest/req_ibk_biz_statement", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BIZ_OVERDUE: ServiceDef = ServiceDef { name: "requestIbkBizOverdue", endpoint: "/rest/req_ibk_biz_overdue", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BIZ_SLIP_HISTORY: ServiceDef = ServiceDef { name: "requestIbkBizSlipHistory", endpoint: "/rest/req_ibk_biz_slip_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_IBK_BIZ_TRANSIT_HISTORY: ServiceDef = ServiceDef { name: "requestIbkBizTransitHistory", endpoint: "/rest/req_ibk_biz_transit_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_LOCAL_TAX_PAYMENT: ServiceDef = ServiceDef { name: "requestLocalTaxPayment", endpoint: "/rest/req_local_tax_payment", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_POLICE_PENALTY: ServiceDef = ServiceDef { name: "requestPolicePenalty", endpoint: "/rest/req_police_penalty", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_MORTGAGE_LOAN: ServiceDef = ServiceDef { name: "requestMortgageLoan", endpoint: "/rest/req_mortgage_loan", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HOUSING_REFUND_BALANCE: ServiceDef = ServiceDef { name: "requestHousingRefundBalance", endpoint: "/rest/req_housing_refund_balance", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HOUSING_PENSION_BALANCE: ServiceDef = ServiceDef { name: "requestHousingPensionBalance", endpoint: "/rest/req_housing_pension_balance", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HOUSING_LOAN_STAGE: ServiceDef = ServiceDef { name: "requestHousingLoanStage", endpoint: "/rest/req_housing_loan_stage", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_MORTGAGE_APPLICATION: ServiceDef = ServiceDef { name: "requestMortgageApplication", endpoint: "/rest/req_mortgage_application", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_PARKING_FINE_TARGET: ServiceDef = ServiceDef { name: "requestParkingFineTarget", endpoint: "/rest/req_parking_fine_target", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_CONFIRM_VERIFY: ServiceDef = ServiceDef { name: "requestConfirmVerify", endpoint: "/rest/req_confirm_verify", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_POWER_BILL: ServiceDef = ServiceDef { name: "requestPowerBill", endpoint: "/rest/req_power_bill", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_MILITARY_SERVICE_CERT: ServiceDef = ServiceDef { name: "requestMilitaryServiceCert", endpoint: "/rest/req_military_service_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_DRIVER_CAREER_CERT: ServiceDef = ServiceDef { name: "requestDriverCareerCert", endpoint: "/rest/req_driver_career_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_LOCAL_TAX_CLEARANCE_CERT: ServiceDef = ServiceDef { name: "requestLocalTaxClearanceCert", endpoint: "/rest/req_local_tax_clearance_cert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_BUILDING_REGISTER_CHO: ServiceDef = ServiceDef { name: "requestBuildingRegisterCho", endpoint: "/rest/req_building_register_cho", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_LAND_REGISTER: ServiceDef = ServiceDef { name: "requestLandRegister", endpoint: "/rest/req_land_register", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_CADASTRAL_MAP: ServiceDef = ServiceDef { name: "requestCadastralMap", endpoint: "/rest/req_cadastral_map", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_FOREST_MAP: ServiceDef = ServiceDef { name: "requestForestMap", endpoint: "/rest/req_forest_map", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_TAX_RETURN_PDF: ServiceDef = ServiceDef { name: "requestTaxReturnPdf", endpoint: "/rest/req_tax_return_pdf", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_BUSINESS_SALES: ServiceDef = ServiceDef { name: "requestBusinessSales", endpoint: "/rest/req_business_sales", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_BUSINESS_PURCHASE: ServiceDef = ServiceDef { name: "requestBusinessPurchase", endpoint: "/rest/req_business_purchase", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_ETAX_SALES_LIST: ServiceDef = ServiceDef { name: "requestEtaxSalesList", endpoint: "/rest/req_etax_sales_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_ETAX_PURCHASE_LIST: ServiceDef = ServiceDef { name: "requestEtaxPurchaseList", endpoint: "/rest/req_etax_purchase_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_ETAX_SALES_SUMMARY: ServiceDef = ServiceDef { name: "requestEtaxSalesSummary", endpoint: "/rest/req_etax_sales_summary", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_ETAX_PURCHASE_SUMMARY: ServiceDef = ServiceDef { name: "requestEtaxPurchaseSummary", endpoint: "/rest/req_etax_purchase_summary", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_ETAX_STATS: ServiceDef = ServiceDef { name: "requestEtaxStats", endpoint: "/rest/req_etax_stats", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_ETAX_CLIENT_LIST: ServiceDef = ServiceDef { name: "requestEtaxClientList", endpoint: "/rest/req_etax_client_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_ETAX_ITEM_LIST: ServiceDef = ServiceDef { name: "requestEtaxItemList", endpoint: "/rest/req_etax_item_list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_ETAX_ISSUE: ServiceDef = ServiceDef { name: "requestEtaxIssue", endpoint: "/rest/req_etax_issue", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_ETAX_AMEND: ServiceDef = ServiceDef { name: "requestEtaxAmend", endpoint: "/rest/req_etax_amend", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_ETAX_STATUS: ServiceDef = ServiceDef { name: "requestEtaxStatus", endpoint: "/rest/req_etax_status", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_VEHICLE_HISTORY: ServiceDef = ServiceDef { name: "requestVehicleHistory", endpoint: "/rest/req_vehicle_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_INCOME_BUNDLE: ServiceDef = ServiceDef { name: "requestIncomeBundle", endpoint: "/rest/req_income_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_TAX_BUNDLE: ServiceDef = ServiceDef { name: "requestTaxBundle", endpoint: "/rest/req_tax_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_HOUSING_BUNDLE: ServiceDef = ServiceDef { name: "requestHousingBundle", endpoint: "/rest/req_housing_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REQUEST_LICENSE_BUNDLE: ServiceDef = ServiceDef { name: "requestLicenseBundle", endpoint: "/rest/req_license_bundle", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static KRAS_REPORT_JOBS_CREATE: ServiceDef = ServiceDef { name: "krasReportJobsCreate", endpoint: "/rest/kras_report_jobs", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static KRAS_REPORT_JOBS_STATUS: ServiceDef = ServiceDef { name: "krasReportJobsStatus", endpoint: "/rest/kras_report_jobs/status", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static KRAS_REPORT_JOBS_PDF: ServiceDef = ServiceDef { name: "krasReportJobsPdf", endpoint: "/rest/kras_report_jobs/pdf", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 35000, filename: Some("kras_report_jobs_pdf") };
pub static IROS_MONITOR_REGISTER: ServiceDef = ServiceDef { name: "irosMonitorRegister", endpoint: "/rest/iros_monitor", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 65000, filename: None };
pub static IROS_MONITOR_STATUS: ServiceDef = ServiceDef { name: "irosMonitorStatus", endpoint: "/rest/iros_monitor/status", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IROS_MONITOR_CHANGED: ServiceDef = ServiceDef { name: "irosMonitorChanged", endpoint: "/rest/iros_monitor/changed", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IROS_MONITOR_LIST: ServiceDef = ServiceDef { name: "irosMonitorList", endpoint: "/rest/iros_monitor/list", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BIZ_SEARCH: ServiceDef = ServiceDef { name: "bizSearch", endpoint: "/rest/biz_search", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static REVERSE_IP: ServiceDef = ServiceDef { name: "reverseIp", endpoint: "/rest/reverse_ip", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static IP_HISTORY: ServiceDef = ServiceDef { name: "ipHistory", endpoint: "/rest/ip_history", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static URL_HTML: ServiceDef = ServiceDef { name: "urlHtml", endpoint: "/rest/url_html", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 80000, filename: None };
pub static URL_SIMILARITY: ServiceDef = ServiceDef { name: "urlSimilarity", endpoint: "/rest/url_similarity", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 80000, filename: None };
pub static GOOGLE_LENS_SEARCH: ServiceDef = ServiceDef { name: "googleLensSearch", endpoint: "/rest/google_lens_search", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static CRAWL_YOUTUBE: ServiceDef = ServiceDef { name: "crawlYoutube", endpoint: "/rest/crawl_youtube", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 50000, filename: None };
pub static URL_TO_MARKDOWN: ServiceDef = ServiceDef { name: "urlToMarkdown", endpoint: "/rest/url_to_markdown", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static WEB_CAPTURE_EXTRACT: ServiceDef = ServiceDef { name: "webCaptureExtract", endpoint: "/rest/web_capture_extract", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 90000, filename: None };
pub static STT: ServiceDef = ServiceDef { name: "stt", endpoint: "/rest/stt", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 605000, filename: None };
pub static VOICE_CHANGE: ServiceDef = ServiceDef { name: "voiceChange", endpoint: "/rest/voice_change", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 35000, filename: Some("voice_change") };
pub static FACE_BLUR: ServiceDef = ServiceDef { name: "faceBlur", endpoint: "/rest/face_blur", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 40000, filename: Some("face_blur") };
pub static PDF_TO_DOCX: ServiceDef = ServiceDef { name: "pdfToDocx", endpoint: "/rest/pdf_to_docx", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 65000, filename: Some("pdf_to_docx") };
pub static PDF_TO_IMAGE: ServiceDef = ServiceDef { name: "pdfToImage", endpoint: "/rest/pdf_to_image", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 65000, filename: Some("pdf_to_image") };
pub static PDF_MERGE: ServiceDef = ServiceDef { name: "pdfMerge", endpoint: "/rest/pdf_merge", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 65000, filename: Some("pdf_merge") };
pub static DOCX_TO_PDF: ServiceDef = ServiceDef { name: "docxToPdf", endpoint: "/rest/docx_to_pdf", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 125000, filename: Some("docx_to_pdf") };
pub static FILE_CONVERT: ServiceDef = ServiceDef { name: "fileConvert", endpoint: "/rest/file_convert", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 125000, filename: Some("file_convert") };
pub static HWP_TO_PDF: ServiceDef = ServiceDef { name: "hwpToPdf", endpoint: "/rest/hwp_to_pdf", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 125000, filename: Some("hwp_to_pdf") };
pub static FILE_TO_MARKDOWN: ServiceDef = ServiceDef { name: "fileToMarkdown", endpoint: "/rest/file_to_markdown", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 125000, filename: None };
pub static FILE_CONVERT_FORMATS: ServiceDef = ServiceDef { name: "fileConvertFormats", endpoint: "/rest/file_convert/formats", method: Method::Get, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BASE64_TO_IMAGE: ServiceDef = ServiceDef { name: "base64ToImage", endpoint: "/rest/base64_to_image", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 35000, filename: Some("base64_to_image") };
pub static SET_WATERMARK: ServiceDef = ServiceDef { name: "setWatermark", endpoint: "/rest/set_watermark", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 35000, filename: Some("set_watermark") };
pub static GET_WATERMARK: ServiceDef = ServiceDef { name: "getWatermark", endpoint: "/rest/get_watermark", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static DRAW_WATERMARK_PDF: ServiceDef = ServiceDef { name: "drawWatermarkPdf", endpoint: "/rest/draw_watermark_pdf", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 35000, filename: Some("draw_watermark_pdf") };
pub static DRAW_WATERMARK_IMAGE: ServiceDef = ServiceDef { name: "drawWatermarkImage", endpoint: "/rest/draw_watermark_image", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 35000, filename: Some("draw_watermark_image") };
pub static REMOVE_WATERMARK_IMAGE: ServiceDef = ServiceDef { name: "removeWatermarkImage", endpoint: "/rest/remove_watermark_image", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 75000, filename: Some("remove_watermark_image") };
pub static REMOVE_WATERMARK_PDF: ServiceDef = ServiceDef { name: "removeWatermarkPdf", endpoint: "/rest/remove_watermark_pdf", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 135000, filename: Some("remove_watermark_pdf") };
pub static REMOVE_WATERMARK_VIDEO: ServiceDef = ServiceDef { name: "removeWatermarkVideo", endpoint: "/rest/remove_watermark_video", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 315000, filename: Some("remove_watermark_video") };
pub static NSFW_DETECTION: ServiceDef = ServiceDef { name: "nsfwDetection", endpoint: "/rest/nsfw_detection", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static IMAGE_SIMILARITY: ServiceDef = ServiceDef { name: "imageSimilarity", endpoint: "/rest/image_similarity", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static VIDEO_TO_MP3: ServiceDef = ServiceDef { name: "videoToMp3", endpoint: "/rest/video_to_mp3", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 65000, filename: Some("video_to_mp3") };
pub static EXTRACT_VIDEO_THUMBNAIL: ServiceDef = ServiceDef { name: "extractVideoThumbnail", endpoint: "/rest/extract_video_thumbnail", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 65000, filename: Some("extract_video_thumbnail") };
pub static WORD_CLOUD: ServiceDef = ServiceDef { name: "wordCloud", endpoint: "/rest/word_cloud", method: Method::Post, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 80000, filename: Some("word_cloud") };
pub static FACE_DETECTION: ServiceDef = ServiceDef { name: "faceDetection", endpoint: "/rest/face_detection", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 40000, filename: None };
pub static KYC_VERIFY: ServiceDef = ServiceDef { name: "kycVerify", endpoint: "/rest/kyc_verify", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 95000, filename: None };
pub static LLM_MODELS: ServiceDef = ServiceDef { name: "llmModels", endpoint: "/rest/llm/models", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static LLM_CHAT: ServiceDef = ServiceDef { name: "llmChat", endpoint: "/rest/llm/chat", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 620000, filename: None };
pub static IMAGE_BATCH_STATUS: ServiceDef = ServiceDef { name: "imageBatchStatus", endpoint: "/rest/image-generation/jobs/{job_id}", method: Method::Get, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static IMAGE_BATCH_RESULT: ServiceDef = ServiceDef { name: "imageBatchResult", endpoint: "/rest/image-generation/jobs/{job_id}/images/{index}", method: Method::Get, body: BodyKind::Form, output: OutputKind::Auto, timeout_ms: 35000, filename: Some("image_batch_result") };
pub static LLM_SESSIONS: ServiceDef = ServiceDef { name: "llmSessions", endpoint: "/rest/llm/sessions/create", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static TEXT_PRONUNCIATION: ServiceDef = ServiceDef { name: "textPronunciation", endpoint: "/rest/llm/text_pronunciation", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 140000, filename: None };

pub static ALL: [&ServiceDef; 756] = [
    &BUSINESS_DETAILS,
    &VENTURE_BUSINESS,
    &ECOMMERCE_REGISTRATION,
    &TRACK_PARCEL,
    &TRACK_PARCEL_AUTO,
    &VALIDATE_EMAIL,
    &VALIDATE_PHONE,
    &HOLIDAYS,
    &SEARCH_ADDRESS,
    &VEHICLE_MODEL_INFO,
    &VEHICLE_CATALOG,
    &OCR,
    &READ_BUSINESS_DOCUMENT,
    &FACE_SIMILARITY,
    &MASK_RESIDENT_NUMBER,
    &MASK_RESIDENCE_CARD,
    &MASK_PASSPORT,
    &MASK_ID_CARD,
    &MASK_DRIVER_LICENSE,
    &DNS_LOOKUP,
    &GEOLOCATE,
    &WHOIS,
    &GOOGLE_SEARCH,
    &GOOGLE_IMAGE_SEARCH,
    &GOOGLE_NEWS_SEARCH,
    &GOOGLE_SHOPPING_SEARCH,
    &GOOGLE_MAPS_SEARCH,
    &GOOGLE_RANK_CHECK,
    &INSTAGRAM_PROFILE,
    &INSTAGRAM_POST,
    &TIKTOK_PROFILE,
    &AMAZON_PRODUCT,
    &X_PROFILE,
    &X_POST,
    &COUPANG_PRODUCT,
    &NAVER_SHOPPING_PRODUCT,
    &LINKEDIN_PROFILE,
    &LINKEDIN_COMPANY,
    &LINKEDIN_JOB,
    &COURT_AUCTION,
    &COURT_AUCTION_SEARCH,
    &COURT_AUCTION_CHANGES,
    &COURT_AUCTION_PHOTOS,
    &COURT_AUCTION_DOCS,
    &COURT_AUCTION_DOCS_STATUS,
    &COURT_AUCTION_APPRAISAL,
    &COURT_AUCTION_APPRAISAL_STATUS,
    &COURT_AUCTION_JOB,
    &COURT_AUCTION_JOB_FILE,
    &BID_NOTICE,
    &BID_AWARD,
    &DART_DISCLOSURE,
    &DART_COMPANY,
    &DART_FINANCIALS,
    &RTMS_TRADE,
    &RTMS_RENT,
    &REGISTRY_DOC_VERIFY,
    &REGISTRY_PDF_PARSE,
    &CORP_FINANCE,
    &BUILDING_REGISTER,
    &APP_REVIEWS,
    &VEHICLE_EMISSION,
    &EXCHANGE_RATE,
    &VEHICLE_RECALL,
    &HIPASS_UNPAID,
    &BUILDING_USE_CHECK,
    &REGISTRY_OWNER_MATCH,
    &REGISTRY_SECURED_RIGHTS,
    &REGISTRY_RESTRICTIONS,
    &JEONSE_REGISTRY_CHECK,
    &DEBARRED_CHECK,
    &VEHICLE_FLOOD_CHECK,
    &VEHICLE_RECALL_CHECK,
    &USED_CAR_CHECK,
    &REGISTRY_TRUST_CHECK,
    &REGISTRY_SHARED_OWNERSHIP,
    &BUILDING_AGE_CHECK,
    &BIZ_ACTIVE_CHECK,
    &BIZ_CEO_MATCH,
    &PARTNER_ONBOARDING_CHECK,
    &SALE_REGISTRY_CHECK,
    &VEHICLE_TAX_CALC,
    &GEO_STANDARDIZE,
    &GEO_BATCH_GEOCODE,
    &GEO_REVERSE,
    &GEO_ADDRESS_SEARCH,
    &GEO_PLACE_SEARCH,
    &GEO_ADMIN_CODE,
    &GEO_COMPARE_ADDRESS,
    &GEO_MEASURE,
    &GEO_GEOJSON_ANALYZE,
    &GEO_ADDRESS_QUALITY,
    &GEO_ADDRESS_AUTOCOMPLETE,
    &GEO_DISTRICT_BOUNDARY,
    &GEO_NEIGHBORHOOD,
    &REGISTRY_REALESTATE_SEARCH,
    &REGISTRY_CORPORATE_SEARCH,
    &CREATE_REGISTRY_REALESTATE_JOB,
    &CREATE_REGISTRY_CORPORATE_JOB,
    &SCREENSHOT,
    &YOUTUBE_METADATA,
    &YOUTUBE_THUMBNAIL,
    &YOUTUBE_SUBTITLE_LIST,
    &YOUTUBE_SUBTITLE,
    &YOUTUBE_SEARCH,
    &YOUTUBE_CHANNEL,
    &YOUTUBE_PLAYLIST,
    &YOUTUBE_HASHTAG,
    &YOUTUBE_COMMENTS,
    &CREATE_TTS_JOB,
    &CREATE_VIDEO_JOB,
    &HTML_TO_PDF,
    &DOCUMENT_CREATE,
    &DOCUMENT_LIST,
    &DOCUMENT_GET,
    &DOCUMENT_UPDATE,
    &DOCUMENT_DELETE,
    &DOCUMENT_AI_WRITE,
    &DOCUMENT_QUOTE,
    &DOCUMENT_DOWNLOAD,
    &DOCUMENT_QUOTA,
    &DOCUMENT_TEMPLATE,
    &DOCUMENT_TEMPLATES,
    &DOCUMENT_ASSIST,
    &DOCUMENT_REVIEW,
    &DOCUMENT_ATTACHMENT_LIST,
    &DOCUMENT_ATTACHMENT_ADD,
    &DOCUMENT_ATTACHMENT_REMOVE,
    &DOCUMENT_DOWNLOAD_BUNDLE,
    &DOCUMENT_DOWNLOAD_PDF,
    &DOCUMENT_WORKFLOW_QUOTE,
    &DOCUMENT_WORKFLOW_START,
    &DOCUMENT_WORKFLOW_GET,
    &DOCUMENT_WORKFLOW_ANSWER,
    &DOCUMENT_WORKFLOW_APPLY,
    &DOCUMENT_WORKFLOW_CANCEL,
    &DOCUMENT_VERIFY,
    &DOCUMENT_FINALIZE,
    &FORM_DOCUMENT,
    &FORM_BUNDLE,
    &FORM_LIST,
    &FORM_FIELDS,
    &FORM_PREVIEW,
    &FORM_AI_FILL,
    &JSON_TO_EXCEL,
    &SUMMARIZE,
    &POLISH,
    &GENERATE_IMAGES,
    &REQUEST_EMPLOYMENT,
    &REQUEST_PERSONAL_INCOME,
    &REQUEST_NPS_JOIN_HISTORY,
    &REQUEST_NPS_DEDUCTION_CERT,
    &REQUEST_NPS_CAREER_HISTORY,
    &REQUEST_NPS_JOIN_CERT,
    &REQUEST_NPS_CAREER_CERT,
    &REQUEST_NPS_LUMP_SUM_CERT,
    &REQUEST_NPS_REHABILITATION_CERT,
    &REQUEST_NPS_PENSION_TAX_CERT,
    &REQUEST_NPS_PENSION_PAYMENT_CERT,
    &REQUEST_NPS_MEMBER_CERT,
    &REQUEST_NPS_PAID_CERT,
    &REQUEST_NPS_CONTRIBUTION_UNPAID_CERT,
    &REQUEST_DRIVING_LICENSE,
    &REQUEST_DRIVING_LICENSE_VALID,
    &REQUEST_HEALTH_CHECKUP,
    &REQUEST_CASH_RECEIPT_DEDUCTION,
    &REQUEST_TAX_RETURN_HISTORY,
    &REQUEST_INCOME_AMOUNT_CERT,
    &REQUEST_PENSION_CREDIT_CERT,
    &REQUEST_FACT_CERT,
    &REQUEST_TAX_CLEARANCE_CERT,
    &REQUEST_INCOME_CERT_BUNDLE,
    &REQUEST_BUSINESS_CERT_BUNDLE,
    &REQUEST_BUSINESS_REGISTRATION_CERT,
    &REQUEST_VAT_TAX_BASE_CERT,
    &REQUEST_FINANCIAL_STATEMENT_CERT,
    &REQUEST_CLOSURE_CERT,
    &REQUEST_RESIDENT_REGISTRATION,
    &REQUEST_RESIDENT_REGISTRATION_CHO,
    &REQUEST_GOV24_BUNDLE,
    &REQUEST_VEHICLE_REGISTER_DOC,
    &REQUEST_NPS_BUNDLE,
    &REQUEST_HOMETAX_BUNDLE,
    &REQUEST_HOMETAX_BIZ_BUNDLE,
    &REQUEST_EFINE_LICENSE_INFO,
    &REQUEST_EFINE_PENALTY_POINTS,
    &REQUEST_EFINE_LICENSE_SUSPENSION,
    &REQUEST_EFINE_LICENSE_INCAPACITY,
    &REQUEST_EFINE_INTERNATIONAL_LICENSE,
    &REQUEST_EFINE_MUIN_LIST,
    &REQUEST_EFINE_FINE_UNPAID,
    &REQUEST_EFINE_FINE_PAID,
    &REQUEST_EFINE_PENALTY_UNPAID,
    &REQUEST_EFINE_PENALTY_PAID,
    &REQUEST_EFINE_VIOLATION_CHECK,
    &REQUEST_EFINE_ACCIDENT_CONFIRM,
    &REQUEST_EFINE_BUNDLE,
    &REQUEST_EMPLOYMENT_INSURANCE_BURDEN,
    &REQUEST_GWANGJU_WATER_BILL,
    &REQUEST_TECH_CERT_VERIFY,
    &REQUEST_SOCIAL_INSURANCE_WORKPLACE,
    &REQUEST_NHIS_PREMIUM_STATUS,
    &REQUEST_ACCIDENT_FREE7Y,
    &REQUEST_FRANCHISE_SALES_TOTAL,
    &REQUEST_BIZ_PURCHASE_TOTAL,
    &REQUEST_CONSUMER_USAGE_TOTAL,
    &REQUEST_STANDARD_PAY_HISTORY,
    &REQUEST_PASSPORT_STATUS,
    &REQUEST_PASSPORT_HISTORY,
    &WEB_SCRAPE,
    &WEB_READER,
    &WEB_MAP,
    &WEB_LINKS,
    &WEB_METADATA,
    &WEB_SITEMAP,
    &WEB_PARSE_PDF,
    &WEB_DIFF,
    &WEB_EXTRACT,
    &WEB_SITE_SEARCH,
    &WEB_SEARCH,
    &WEB_CRAWL,
    &WEB_BATCH_SCRAPE,
    &PRICE_WATCH,
    &SUBSIDY_PROGRAM,
    &COMPANY_NEWS,
    &REALESTATE_NEWS,
    &GET_WEB_JOB,
    &WEB_LLMSTXT,
    &WEB_RESEARCH,
    &FIRECRAWL_SCRAPE,
    &FIRECRAWL_MAP,
    &FIRECRAWL_CRAWL,
    &FIRECRAWL_SEARCH,
    &FIRECRAWL_BATCH_SCRAPE,
    &FIRECRAWL_EXTRACT,
    &JINA_SEARCH,
    &FIRECRAWL_LLMSTXT,
    &FIRECRAWL_DEEP_RESEARCH,
    &JINA_READER_POST,
    &JINA_DEEP_SEARCH,
    &PUBLIC_PRICE,
    &COURT_AUCTION_ADDRESS,
    &COURT_AUCTION_ESTIMATE,
    &COURT_AUCTION_STATS,
    &COURT_AUCTION_MARKET,
    &COURT_AUCTION_RIGHTS,
    &COURT_AUCTION_REPORT,
    &COURT_AUCTION_AI,
    &COURT_AUCTION_BID_CALC,
    &COURT_AUCTION_BATCH,
    &COURT_AUCTION_BRIEF,
    &COURT_AUCTION_RECOMMEND,
    &COURT_AUCTION_COMPARE,
    &COURT_AUCTION_INVESTMENT,
    &COURT_AUCTION_MARKET_REPORT,
    &GEOCODE,
    &BIZ_SEARCH_PRO,
    &BIZ_SEARCH_MARKETING,
    &BIZ_SEARCH_MOBILE,
    &BIZ_SEARCH_EMAIL,
    &BIZ_SEARCH_SELLER,
    &BIZ_SEARCH_FRESH,
    &BIZ_SEARCH_CLOSED,
    &BIZ_SEARCH_FOOD,
    &BIZ_SEARCH_CAFE,
    &BIZ_SEARCH_MEDICAL,
    &BIZ_SEARCH_BEAUTY,
    &BIZ_SEARCH_ACADEMY,
    &BIZ_SEARCH_FACTORY,
    &BIZ_SEARCH_IT,
    &BIZ_SEARCH_CONSTRUCTION,
    &BIZ_SEARCH_REALTY,
    &BIZ_SEARCH_REGION,
    &BIZ_SEARCH_NEARBY,
    &BIZ_SEARCH_SCALE,
    &BIZ_SEARCH_FINANCE,
    &BIZ_SEARCH_VENTURE,
    &BIZ_SEARCH_PROCUREMENT,
    &BIZ_SEARCH_STATS,
    &BIZ_PACKAGE_LEAD,
    &BIZ_PACKAGE_COMPANY,
    &BIZ_PACKAGE_REGION,
    &BIZ_BULK_MATCH,
    &BIZ_ADDRESS_HISTORY,
    &BIZ_WORKFORCE,
    &BIZ_BID_PROFILE,
    &BIZ_CHANGE_FEED,
    &BIZ_DATA_FILE,
    &VEHICLE_VIN,
    &VEHICLE_MAINTENANCE_KIT,
    &IP_INTEL,
    &REQUEST_FAMILY_CERT_BASIC,
    &REQUEST_FAMILY_CERT_FAMILY,
    &REQUEST_FAMILY_CERT_MARRIAGE,
    &REQUEST_FAMILY_CERT_BASIC_DETAIL,
    &REQUEST_FAMILY_CERT_FAMILY_DETAIL,
    &REQUEST_FAMILY_CERT_MARRIAGE_DETAIL,
    &REQUEST_FAMILY_CERT_ADOPTION,
    &REQUEST_FAMILY_CERT_ADOPTION_DETAIL,
    &REQUEST_FAMILY_CERT_FULL_ADOPTION,
    &REQUEST_FAMILY_CERT_FULL_ADOPTION_DETAIL,
    &REQUEST_NHIS_PAYMENT_CERTIFICATE,
    &REQUEST_WITHHOLDING_SUBMIT_HISTORY,
    &REQUEST_WAGE_INCOME_STATEMENT,
    &REQUEST_VEHICLE_OWNER_VERIFY,
    &REQUEST_IMMIGRATION_FACT_CERT,
    &REQUEST_NHIS_BUNDLE,
    &REQUEST_FAMILY_CERT_BUNDLE,
    &REQUEST_NPS_CERT_BUNDLE,
    &REQUEST_NPS_INSOLVENCY_BUNDLE,
    &REQUEST_PKG_DRIVER_HIRING_CHECK,
    &REQUEST_PKG_CAREER_VERIFICATION,
    &REQUEST_PKG_YEAR_END_TAX_CHECK,
    &REQUEST_PKG_PERSONAL_REHABILITATION_CHECK,
    &REQUEST_PKG_BUSINESS_LOAN_CHECK,
    &REQUEST_PKG_BUSINESS_CLOSURE_CHECK,
    &REQUEST_PKG_RENTAL_ELIGIBILITY_CHECK,
    &REQUEST_PKG_TRAFFIC_ACCIDENT_CHECK,
    &REQUEST_PKG_HEALTHCARE_CHECK,
    &REQUEST_PKG_VAT_FILING_CHECK,
    &REQUEST_PKG_FRANCHISE_SALES_CHECK,
    &REQUEST_PKG_COUNTERPARTY_DOCS_CHECK,
    &VEHICLE_TOTAL_CHECK,
    &REALESTATE_TOTAL_CHECK,
    &THREAT_IP_CHECK,
    &THREAT_WALLET_CHECK,
    &THREAT_PHONE_CHECK,
    &THREAT_IP_LIST,
    &IP_THREAT,
    &IP_THREAT_BULK,
    &IP_THREAT_FEED,
    &REGISTRY_AI_ANALYSIS,
    &REGISTRY_REALESTATE_AI,
    &COURT_AUCTION_RIGHTS_AI_REQUEST,
    &COURT_AUCTION_RIGHTS_AI_RESULT,
    &COURT_AUCTION_RIGHTS_AI,
    &COURT_AUCTION_TOTAL_AI_REQUEST,
    &COURT_AUCTION_TOTAL_AI_RESULT,
    &COURT_AUCTION_TOTAL_AI,
    &DART_FINANCIAL_TREND,
    &DART_OWNERSHIP,
    &DART_COMPANY_REPORT,
    &REGISTRY_RISK,
    &LEASE_SAFETY_CHECK,
    &COUNTERPARTY_COMPLIANCE_REPORT,
    &NAVER_RANK,
    &JOB_POSTINGS,
    &HIRING_SIGNAL,
    &USED_CAR_PRICE,
    &CAR_MARKET_TREND,
    &APT_SCHOOL,
    &COMMERCIAL_ZONE,
    &AUCTION_INSIGHT,
    &CALL_API,
    &REQUEST_NHIS_PREMIUM_ARREARS_CHECK,
    &REQUEST_VEHICLE_STATUS_CHECK,
    &REQUEST_VEHICLE_COMMERCIAL_CHECK,
    &REQUEST_VEHICLE_VIN_MATCH,
    &REQUEST_VEHICLE_INSPECTION_DUE,
    &REQUEST_VEHICLE_LIEN_CHECK,
    &REQUEST_VEHICLE_TAX_CHECK,
    &REQUEST_VEHICLE_INSURANCE_CHECK,
    &REQUEST_VEHICLE_TUNING_CHECK,
    &REQUEST_VEHICLE_TOTAL_LOSS_CHECK,
    &REQUEST_LOCAL_TAX_ARREARS_CHECK,
    &REQUEST_LANDLORD_TAX_ARREARS_CHECK,
    &REQUEST_BUILDING_OWNER_MATCH,
    &REGISTRY_CASE_STATUS,
    &SANCTIONS_SCREENING,
    &GEO_INTEL_POPULATION,
    &GEO_INTEL_HOUSEHOLD,
    &GEO_INTEL_COMPANY,
    &GEO_INTEL_BOUNDARY,
    &GEO_INTEL_TRANSCOORD,
    &GEO_INTEL_REVERSE,
    &GEO_INTEL_LIVING_POP,
    &GEO_INTEL_LIVING_POP_DISTRICT,
    &GEO_INTEL_EST_SALES,
    &GEO_INTEL_SUBWAY_FLOW,
    &BIZ_DENSITY,
    &BIZ_INDUSTRY_MIX,
    &BIZ_OPEN_CLOSE,
    &BIZ_COMPETITORS,
    &BIZ_VACANCY_SCAN,
    &BIZ_STATUS_LOOKUP,
    &BIZ_SURVIVAL_STATS,
    &BIZ_COMPARE,
    &BIZ_HEAT_GRID,
    &BIZ_NEW_STORES,
    &AUCTION_LOCATION_BRIEF,
    &BUILDING_AREA_CHECK,
    &LAND_ZONING_CHECK,
    &BUILDING_SEISMIC_CHECK,
    &BUILDING_PARKING_ELEVATOR_CHECK,
    &ACCOUNT_HOLDER_MATCH,
    &BUILDING_PROFILE_AUTOFILL,
    &BIZ_INVOICE_READY,
    &BIZ_REGISTRY_SUMMARY,
    &BIZ_MONTHLY_SALES_ESTIMATE,
    &WEB_PAGE_DIFF_CHECK,
    &JEONSE_RATIO_CHECK,
    &BIZ_DENSITY_CHECK,
    &VIN_DECODE_CHECK,
    &TIRE_SIZE_MATCH,
    &WEBHOOK_SIGNATURE_VERIFY,
    &BUSINESS_DOC_VALID,
    &DOC_STRUCT_READY,
    &DOC_SCHEMA_EXTRACT,
    &CONTRACT_CLAUSE_EXTRACT,
    &TEXT_TRANSLATE,
    &TEXT_EMBEDDING,
    &APT_PRICE_TREND,
    &SEOUL_POPTIME_REPORT,
    &SEOUL_POP_COMPARE,
    &SEOUL_POP_TREND,
    &GEO_AGE_STRUCTURE,
    &GEO_EXTINCTION_INDEX,
    &SEOUL_SUBWAY_CROWD_CHECK,
    &SEOUL_POP_EVENING_CHECK,
    &BIZ_OPEN_CLOSE_CHECK,
    &BIZ_SURVIVAL_CHECK,
    &BIZ_VACANCY_CHECK,
    &BIZ_STATUS_CHECK,
    &BIZ_AREA_COMPARE,
    &BIZ_NEW_STORES_CHECK,
    &TOLL_FARE,
    &CHARGING_STATION,
    &CORP_OUTLINE_LOOKUP,
    &BIZ_LICENSE_LOOKUP,
    &BID_CONTRACT_LOOKUP,
    &IP_GEO_BASIC,
    &IP_GEO_DETAIL,
    &IP_ASN,
    &IP_ISP,
    &IP_DOMAIN,
    &IP_CONNECTION_TYPE,
    &IP_NETWORK,
    &IP_GEO_CONFIDENCE,
    &IP_EU_CHECK,
    &IP_COMPANY,
    &IP_VPN_CHECK,
    &IP_PROXY_CHECK,
    &IP_HOSTING_CHECK,
    &IP_TOR_CHECK,
    &IP_ANONYMOUS,
    &IP_RISK_SCORE,
    &IP_REGION_POLICY,
    &IP_BOT_LIKELIHOOD,
    &IP_GEO_BATCH,
    &IMAGE_QUOTE,
    &DOC_STRUCT,
    &TRANSFER1WON,
    &ACCOUNT_REALNAME,
    &BANK_CODE,
    &SEOMIN_LOAN_PRODUCTS,
    &FUND_PRODUCTS,
    &DISCLOSURE_INFO,
    &STOCK_ISSUANCE,
    &GOVERNANCE_DISCLOSURE,
    &MARKET_OTHER_DISCLOSURE,
    &RETIREMENT_PENSION_PRODUCTS,
    &VARIABLE_INSURANCE_PRODUCTS,
    &MARKET_STATISTICS,
    &DERIVATIVE_STATISTICS,
    &TRADE_FX_RATE,
    &RENT_LOAN_RATE,
    &RENT_LOAN_RATE_BY_SEGMENT,
    &U_LOAN_RATE,
    &MORTGAGE_SALES_BY_REGION,
    &CORP_FINANCIAL_STATEMENTS,
    &LOAN_INTEREST_RATE,
    &INTL_INTEREST_RATE,
    &IDENTI_CARD1,
    &IDENTI_CARD2,
    &IDENTI_CARD3,
    &IDENTI_CARD4,
    &IDENTI_CARD5,
    &IDENTI_CARD_IMAGE1,
    &IDENTI_CARD_IMAGE2,
    &IDENTI_CARD_IMAGE3,
    &IDENTI_CARD_IMAGE4,
    &IDENTI_CARD_IMAGE5,
    &NAME_RRN_AUTH,
    &PAYMENT_CARD_OCR,
    &OCR_IDENTI1,
    &OCR_IDENTI2,
    &OCR_IDENTI3,
    &OCR_IDENTI4,
    &OCR_IDENTI5,
    &LAND_RT_PRICE,
    &REQUEST_PCCC,
    &GET_CAR_FLOODING,
    &GET_CAR_SCRAP,
    &VEHICLE_PARTS,
    &VEHICLE_PART,
    &VEHICLE_PART_FIT,
    &EMAIL_RISK_BATCH,
    &CHECK_SPAM_NUMBER,
    &INFO,
    &DEBARRED_COMPANY,
    &LAND_INFO,
    &TAX_CERT_VERIFY,
    &TAX_INVOICE_THIRD_PARTY_CHECK,
    &STD_PRICE_COMMERCIAL,
    &BUILDING_STD_VALUE,
    &HOUSE_MARKET_VALUE,
    &PROPERTY_TRADE_CASES,
    &GEO_SITE_SCORE,
    &GEO_ADDRESS_CLEANUP,
    &REQUEST_BUILDING_REGISTER,
    &REQUEST_CASH_RECEIPT_ISSUE,
    &REQUEST_CASH_RECEIPT_CANCEL,
    &REQUEST_CASH_RECEIPT_AMEND,
    &REQUEST_CASH_RECEIPT_LIST,
    &REQUEST_INCOME_BY_PAYER,
    &REQUEST_INCOME_DATA_CHECK,
    &REQUEST_TAX_PAYMENT_HISTORY,
    &REQUEST_KB_ACCOUNT_LIST,
    &REQUEST_KB_TRANSACTION_HISTORY,
    &REQUEST_KB_BIZ_ACCOUNT_LIST,
    &REQUEST_KB_BIZ_TRANSACTION_HISTORY,
    &REQUEST_IBK_ACCOUNT_LIST,
    &REQUEST_IBK_TRANSACTION_HISTORY,
    &REQUEST_IBK_BIZ_ACCOUNT_LIST,
    &REQUEST_IBK_BIZ_TRANSACTION_HISTORY,
    &REQUEST_HANA_ACCOUNT_LIST,
    &REQUEST_HANA_TRANSACTION_HISTORY,
    &REQUEST_HANA_BIZ_ACCOUNT_LIST,
    &REQUEST_HANA_BIZ_TRANSACTION_HISTORY,
    &REQUEST_NH_ACCOUNT_LIST,
    &REQUEST_NH_TRANSACTION_HISTORY,
    &REQUEST_KB_ACCOUNT_DETAIL,
    &REQUEST_KB_BIZ_ACCOUNT_DETAIL,
    &REQUEST_IBK_ACCOUNT_DETAIL,
    &REQUEST_IBK_BIZ_ACCOUNT_DETAIL,
    &REQUEST_HANA_ACCOUNT_DETAIL,
    &REQUEST_HANA_BIZ_ACCOUNT_DETAIL,
    &REQUEST_NH_ACCOUNT_DETAIL,
    &REQUEST_KB_TRANSFER_LIMIT,
    &REQUEST_KB_BIZ_TRANSFER_LIMIT,
    &REQUEST_IBK_TRANSFER_LIMIT,
    &REQUEST_IBK_BIZ_TRANSFER_LIMIT,
    &REQUEST_HANA_TRANSFER_LIMIT,
    &REQUEST_HANA_BIZ_TRANSFER_LIMIT,
    &REQUEST_NH_TRANSFER_LIMIT,
    &REQUEST_KB_PASSBOOK_COPY,
    &REQUEST_KB_BIZ_PASSBOOK_COPY,
    &REQUEST_IBK_PASSBOOK_COPY,
    &REQUEST_IBK_BIZ_PASSBOOK_COPY,
    &REQUEST_HANA_PASSBOOK_COPY,
    &REQUEST_HANA_BIZ_PASSBOOK_COPY,
    &REQUEST_NH_PASSBOOK_COPY,
    &REQUEST_KB_BANK_BUNDLE,
    &REQUEST_KB_BIZ_BANK_BUNDLE,
    &REQUEST_IBK_BANK_BUNDLE,
    &REQUEST_IBK_BIZ_BANK_BUNDLE,
    &REQUEST_HANA_BANK_BUNDLE,
    &REQUEST_HANA_BIZ_BANK_BUNDLE,
    &REQUEST_SHINHAN_BIZ_ACCOUNT_LIST,
    &REQUEST_SHINHAN_BIZ_TRANSACTION_HISTORY,
    &REQUEST_SHINHAN_BIZ_ACCOUNT_DETAIL,
    &REQUEST_SHINHAN_BIZ_PASSBOOK_COPY,
    &REQUEST_SHINHAN_BIZ_BANK_BUNDLE,
    &REQUEST_NH_BANK_BUNDLE,
    &REQUEST_SHINHAN_BIZ_TRANSFER_LIMIT,
    &REQUEST_WOORI_BIZ_TRANSFER_LIMIT,
    &REQUEST_NH_BIZ_TRANSFER_LIMIT,
    &REQUEST_BCCARD_BIZ_CARD_LIMIT,
    &REQUEST_SHINHANCARD_BIZ_CARD_LIMIT,
    &REQUEST_HANACARD_BIZ_CARD_LIMIT,
    &REQUEST_HANA_BIZ_CARD_LIMIT,
    &REQUEST_WOORI_BIZ_CARD_LIMIT,
    &REQUEST_SHINHAN_BIZ_CARD_LIMIT,
    &REQUEST_LOTTECARD_BIZ_CARD_LIST,
    &REQUEST_LOTTECARD_BIZ_TRANSACTION_HISTORY,
    &REQUEST_LOTTECARD_BIZ_CARD_LIMIT,
    &REQUEST_SAMSUNGCARD_BIZ_CARD_LIST,
    &REQUEST_SAMSUNGCARD_BIZ_TRANSACTION_HISTORY,
    &REQUEST_SAMSUNGCARD_BIZ_CARD_LIMIT,
    &REQUEST_WOORICARD_BIZ_CARD_LIST,
    &REQUEST_WOORICARD_BIZ_TRANSACTION_HISTORY,
    &REQUEST_WOORICARD_BIZ_CARD_LIMIT,
    &REQUEST_NHCARD_BIZ_CARD_LIST,
    &REQUEST_NHCARD_BIZ_TRANSACTION_HISTORY,
    &REQUEST_NHCARD_BIZ_CARD_LIMIT,
    &REQUEST_HYUNDAICARD_BIZ_CARD_LIST,
    &REQUEST_HYUNDAICARD_BIZ_TRANSACTION_HISTORY,
    &REQUEST_HYUNDAICARD_BIZ_CARD_LIMIT,
    &REQUEST_WOORI_BIZ_ACCOUNT_LIST,
    &REQUEST_WOORI_BIZ_TRANSACTION_HISTORY,
    &REQUEST_WOORI_BIZ_ACCOUNT_DETAIL,
    &REQUEST_NH_BIZ_ACCOUNT_LIST,
    &REQUEST_NH_BIZ_TRANSACTION_HISTORY,
    &REQUEST_KBCARD_BIZ_CARD_LIST,
    &REQUEST_KBCARD_BIZ_CARD_LIMIT,
    &REQUEST_KBCARD_BIZ_CARD_DETAIL,
    &REQUEST_KBCARD_BIZ_TRANSACTION_HISTORY,
    &REQUEST_KBCARD_BIZ_TRANSACTION_DETAIL,
    &REQUEST_KBCARD_BIZ_STATEMENT,
    &REQUEST_KBCARD_BIZ_NEXT_PAYMENT,
    &REQUEST_KBCARD_BIZ_OVERDUE,
    &REQUEST_KBCARD_BIZ_MONTHLY_USAGE,
    &REQUEST_KBCARD_BIZ_SLIP_HISTORY,
    &REQUEST_HANACARD_BIZ_STATEMENT,
    &REQUEST_HANACARD_BIZ_NEXT_PAYMENT,
    &REQUEST_HANACARD_BIZ_OVERDUE,
    &REQUEST_HANACARD_BIZ_MONTHLY_USAGE,
    &REQUEST_HANACARD_BIZ_SLIP_HISTORY,
    &REQUEST_SHINHANCARD_BIZ_STATEMENT,
    &REQUEST_SHINHANCARD_BIZ_NEXT_PAYMENT,
    &REQUEST_SHINHANCARD_BIZ_OVERDUE,
    &REQUEST_SHINHANCARD_BIZ_MONTHLY_USAGE,
    &REQUEST_SHINHANCARD_BIZ_SLIP_HISTORY,
    &REQUEST_LOTTECARD_BIZ_STATEMENT,
    &REQUEST_LOTTECARD_BIZ_NEXT_PAYMENT,
    &REQUEST_LOTTECARD_BIZ_OVERDUE,
    &REQUEST_LOTTECARD_BIZ_MONTHLY_USAGE,
    &REQUEST_LOTTECARD_BIZ_SLIP_HISTORY,
    &REQUEST_WOORICARD_BIZ_STATEMENT,
    &REQUEST_WOORICARD_BIZ_NEXT_PAYMENT,
    &REQUEST_WOORICARD_BIZ_OVERDUE,
    &REQUEST_WOORICARD_BIZ_MONTHLY_USAGE,
    &REQUEST_WOORICARD_BIZ_SLIP_HISTORY,
    &REQUEST_NHCARD_BIZ_STATEMENT,
    &REQUEST_NHCARD_BIZ_NEXT_PAYMENT,
    &REQUEST_NHCARD_BIZ_OVERDUE,
    &REQUEST_NHCARD_BIZ_MONTHLY_USAGE,
    &REQUEST_NHCARD_BIZ_SLIP_HISTORY,
    &REQUEST_HANACARD_BIZ_TRANSACTION_DETAIL,
    &REQUEST_SHINHANCARD_BIZ_TRANSACTION_DETAIL,
    &REQUEST_LOTTECARD_BIZ_TRANSACTION_DETAIL,
    &REQUEST_WOORICARD_BIZ_TRANSACTION_DETAIL,
    &REQUEST_NHCARD_BIZ_TRANSACTION_DETAIL,
    &REQUEST_BCCARD_BIZ_TRANSACTION_DETAIL,
    &REQUEST_WETAX_HISTORY,
    &REQUEST_NH_BIZ_ACCOUNT_DETAIL,
    &REQUEST_NH_BIZ_PASSBOOK_COPY,
    &REQUEST_WOORI_BIZ_PASSBOOK_COPY,
    &REQUEST_NH_BIZ_FOREIGN_ACCOUNT_LIST,
    &REQUEST_NH_BIZ_LOAN_ACCOUNT_LIST,
    &REQUEST_WOORI_BIZ_FOREIGN_ACCOUNT_LIST,
    &REQUEST_WOORI_BIZ_LOAN_ACCOUNT_LIST,
    &REQUEST_NH_BIZ_BANK_BUNDLE,
    &REQUEST_WOORI_BIZ_BANK_BUNDLE,
    &REQUEST_BCCARD_BIZ_CARD_LIST,
    &REQUEST_BCCARD_BIZ_TRANSACTION_HISTORY,
    &REQUEST_SHINHANCARD_BIZ_CARD_LIST,
    &REQUEST_SHINHANCARD_BIZ_TRANSACTION_HISTORY,
    &REQUEST_PKG_CORPORATE_LOAN_CHECK,
    &REQUEST_PKG_PHONE_SALE_CHECK,
    &REQUEST_PKG_PHONE_RECYCLE_CHECK,
    &REQUEST_PKG_RENTAL_CUSTOMER_CHECK,
    &REQUEST_PKG_RENTAL_INSTALL_CHECK,
    &REQUEST_PKG_SELLER_ONBOARDING_CHECK,
    &REQUEST_PKG_RENTAL_BIZ_CHECK,
    &SCOURT_CASE,
    &REQUEST_HANA_BIZ_CARD_LIST,
    &REQUEST_HANA_BIZ_CARD_TRANSACTION_HISTORY,
    &REQUEST_HANACARD_BIZ_CARD_LIST,
    &REQUEST_HANACARD_BIZ_TRANSACTION_HISTORY,
    &REQUEST_SHINHAN_BIZ_CARD_LIST,
    &REQUEST_SHINHAN_BIZ_CARD_TRANSACTION_HISTORY,
    &REQUEST_WOORI_BIZ_CARD_LIST,
    &REQUEST_IBK_BIZ_CARD_LIST,
    &REQUEST_IBK_BIZ_CARD_LIMIT,
    &REQUEST_IBK_BIZ_CARD_TRANSACTION_HISTORY,
    &REQUEST_IBK_BIZ_CARD_TRANSACTION_DETAIL,
    &REQUEST_IBK_BIZ_MONTHLY_USAGE,
    &REQUEST_IBK_BIZ_NEXT_PAYMENT,
    &REQUEST_IBK_BIZ_STATEMENT,
    &REQUEST_IBK_BIZ_OVERDUE,
    &REQUEST_IBK_BIZ_SLIP_HISTORY,
    &REQUEST_IBK_BIZ_TRANSIT_HISTORY,
    &REQUEST_LOCAL_TAX_PAYMENT,
    &REQUEST_POLICE_PENALTY,
    &REQUEST_MORTGAGE_LOAN,
    &REQUEST_HOUSING_REFUND_BALANCE,
    &REQUEST_HOUSING_PENSION_BALANCE,
    &REQUEST_HOUSING_LOAN_STAGE,
    &REQUEST_MORTGAGE_APPLICATION,
    &REQUEST_PARKING_FINE_TARGET,
    &REQUEST_CONFIRM_VERIFY,
    &REQUEST_POWER_BILL,
    &REQUEST_MILITARY_SERVICE_CERT,
    &REQUEST_DRIVER_CAREER_CERT,
    &REQUEST_LOCAL_TAX_CLEARANCE_CERT,
    &REQUEST_BUILDING_REGISTER_CHO,
    &REQUEST_LAND_REGISTER,
    &REQUEST_CADASTRAL_MAP,
    &REQUEST_FOREST_MAP,
    &REQUEST_TAX_RETURN_PDF,
    &REQUEST_BUSINESS_SALES,
    &REQUEST_BUSINESS_PURCHASE,
    &REQUEST_ETAX_SALES_LIST,
    &REQUEST_ETAX_PURCHASE_LIST,
    &REQUEST_ETAX_SALES_SUMMARY,
    &REQUEST_ETAX_PURCHASE_SUMMARY,
    &REQUEST_ETAX_STATS,
    &REQUEST_ETAX_CLIENT_LIST,
    &REQUEST_ETAX_ITEM_LIST,
    &REQUEST_ETAX_ISSUE,
    &REQUEST_ETAX_AMEND,
    &REQUEST_ETAX_STATUS,
    &REQUEST_VEHICLE_HISTORY,
    &REQUEST_INCOME_BUNDLE,
    &REQUEST_TAX_BUNDLE,
    &REQUEST_HOUSING_BUNDLE,
    &REQUEST_LICENSE_BUNDLE,
    &KRAS_REPORT_JOBS_CREATE,
    &KRAS_REPORT_JOBS_STATUS,
    &KRAS_REPORT_JOBS_PDF,
    &IROS_MONITOR_REGISTER,
    &IROS_MONITOR_STATUS,
    &IROS_MONITOR_CHANGED,
    &IROS_MONITOR_LIST,
    &BIZ_SEARCH,
    &REVERSE_IP,
    &IP_HISTORY,
    &URL_HTML,
    &URL_SIMILARITY,
    &GOOGLE_LENS_SEARCH,
    &CRAWL_YOUTUBE,
    &URL_TO_MARKDOWN,
    &WEB_CAPTURE_EXTRACT,
    &STT,
    &VOICE_CHANGE,
    &FACE_BLUR,
    &PDF_TO_DOCX,
    &PDF_TO_IMAGE,
    &PDF_MERGE,
    &DOCX_TO_PDF,
    &FILE_CONVERT,
    &HWP_TO_PDF,
    &FILE_TO_MARKDOWN,
    &FILE_CONVERT_FORMATS,
    &BASE64_TO_IMAGE,
    &SET_WATERMARK,
    &GET_WATERMARK,
    &DRAW_WATERMARK_PDF,
    &DRAW_WATERMARK_IMAGE,
    &REMOVE_WATERMARK_IMAGE,
    &REMOVE_WATERMARK_PDF,
    &REMOVE_WATERMARK_VIDEO,
    &NSFW_DETECTION,
    &IMAGE_SIMILARITY,
    &VIDEO_TO_MP3,
    &EXTRACT_VIDEO_THUMBNAIL,
    &WORD_CLOUD,
    &FACE_DETECTION,
    &KYC_VERIFY,
    &LLM_MODELS,
    &LLM_CHAT,
    &IMAGE_BATCH_STATUS,
    &IMAGE_BATCH_RESULT,
    &LLM_SESSIONS,
    &TEXT_PRONUNCIATION,
];
