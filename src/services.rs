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
pub static COURT_AUCTION_JOB: ServiceDef = ServiceDef { name: "courtAuctionJob", endpoint: "/rest/court_auction_jobs", method: Method::Get, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 20000, filename: None };
pub static COURT_AUCTION_JOB_FILE: ServiceDef = ServiceDef { name: "courtAuctionJobFile", endpoint: "/rest/court_auction_jobs", method: Method::Get, body: BodyKind::Form, output: OutputKind::Binary, timeout_ms: 120000, filename: Some("court_auction_file") };
pub static BID_NOTICE: ServiceDef = ServiceDef { name: "bidNotice", endpoint: "/rest/bid_notice", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static BID_AWARD: ServiceDef = ServiceDef { name: "bidAward", endpoint: "/rest/bid_award", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static DART_DISCLOSURE: ServiceDef = ServiceDef { name: "dartDisclosure", endpoint: "/rest/dart_disclosure", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static DART_COMPANY: ServiceDef = ServiceDef { name: "dartCompany", endpoint: "/rest/dart_company", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static DART_FINANCIALS: ServiceDef = ServiceDef { name: "dartFinancials", endpoint: "/rest/dart_financials", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static RTMS_TRADE: ServiceDef = ServiceDef { name: "rtmsTrade", endpoint: "/rest/rtms_trade", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static RTMS_RENT: ServiceDef = ServiceDef { name: "rtmsRent", endpoint: "/rest/rtms_rent", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static REGISTRY_DOC_VERIFY: ServiceDef = ServiceDef { name: "registryDocVerify", endpoint: "/rest/registry_doc_verify", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
pub static CORP_FINANCE: ServiceDef = ServiceDef { name: "corpFinance", endpoint: "/rest/corp_finance", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static BUILDING_REGISTER: ServiceDef = ServiceDef { name: "buildingRegister", endpoint: "/rest/bldrgst", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static APP_REVIEWS: ServiceDef = ServiceDef { name: "appReviews", endpoint: "/rest/app_reviews", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 35000, filename: None };
pub static VEHICLE_EMISSION: ServiceDef = ServiceDef { name: "vehicleEmission", endpoint: "/rest/vehicle_emission", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 25000, filename: None };
pub static EXCHANGE_RATE: ServiceDef = ServiceDef { name: "exchangeRate", endpoint: "/rest/exchange_rate", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 25000, filename: None };
pub static VEHICLE_RECALL: ServiceDef = ServiceDef { name: "vehicleRecall", endpoint: "/rest/vehicle_recall", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 45000, filename: None };
pub static HIPASS_UNPAID: ServiceDef = ServiceDef { name: "hipassUnpaid", endpoint: "/rest/hipass_unpaid", method: Method::Post, body: BodyKind::Form, output: OutputKind::Json, timeout_ms: 30000, filename: None };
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

pub static ALL: [&ServiceDef; 220] = [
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
    &CORP_FINANCE,
    &BUILDING_REGISTER,
    &APP_REVIEWS,
    &VEHICLE_EMISSION,
    &EXCHANGE_RATE,
    &VEHICLE_RECALL,
    &HIPASS_UNPAID,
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
];
