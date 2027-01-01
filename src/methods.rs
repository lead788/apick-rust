// 자동 생성 파일입니다. tools/generate.js 로 다시 만드세요. 직접 고치지 마세요.
use crate::services;
use crate::{Body, Client, Error, Response};

impl Client {
    pub fn business_details(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BUSINESS_DETAILS, body)
    }
    pub fn venture_business(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VENTURE_BUSINESS, body)
    }
    pub fn ecommerce_registration(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::ECOMMERCE_REGISTRATION, body)
    }
    pub fn track_parcel(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::TRACK_PARCEL, body)
    }
    pub fn track_parcel_auto(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::TRACK_PARCEL_AUTO, body)
    }
    pub fn validate_email(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VALIDATE_EMAIL, body)
    }
    pub fn validate_phone(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VALIDATE_PHONE, body)
    }
    pub fn holidays(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::HOLIDAYS, body)
    }
    pub fn search_address(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::SEARCH_ADDRESS, body)
    }
    pub fn vehicle_model_info(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VEHICLE_MODEL_INFO, body)
    }
    pub fn vehicle_catalog(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VEHICLE_CATALOG, body)
    }
    pub fn ocr(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::OCR, body)
    }
    pub fn read_business_document(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::READ_BUSINESS_DOCUMENT, body)
    }
    pub fn face_similarity(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FACE_SIMILARITY, body)
    }
    pub fn mask_resident_number(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::MASK_RESIDENT_NUMBER, body)
    }
    pub fn mask_residence_card(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::MASK_RESIDENCE_CARD, body)
    }
    pub fn mask_passport(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::MASK_PASSPORT, body)
    }
    pub fn mask_id_card(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::MASK_ID_CARD, body)
    }
    pub fn mask_driver_license(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::MASK_DRIVER_LICENSE, body)
    }
    pub fn dns_lookup(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DNS_LOOKUP, body)
    }
    pub fn geolocate(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEOLOCATE, body)
    }
    pub fn whois(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WHOIS, body)
    }
    pub fn google_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GOOGLE_SEARCH, body)
    }
    pub fn google_image_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GOOGLE_IMAGE_SEARCH, body)
    }
    pub fn google_news_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GOOGLE_NEWS_SEARCH, body)
    }
    pub fn google_shopping_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GOOGLE_SHOPPING_SEARCH, body)
    }
    pub fn google_maps_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GOOGLE_MAPS_SEARCH, body)
    }
    pub fn google_rank_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GOOGLE_RANK_CHECK, body)
    }
    pub fn instagram_profile(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::INSTAGRAM_PROFILE, body)
    }
    pub fn instagram_post(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::INSTAGRAM_POST, body)
    }
    pub fn tiktok_profile(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::TIKTOK_PROFILE, body)
    }
    pub fn amazon_product(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::AMAZON_PRODUCT, body)
    }
    pub fn x_profile(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::X_PROFILE, body)
    }
    pub fn x_post(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::X_POST, body)
    }
    pub fn coupang_product(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COUPANG_PRODUCT, body)
    }
    pub fn naver_shopping_product(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::NAVER_SHOPPING_PRODUCT, body)
    }
    pub fn linkedin_profile(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::LINKEDIN_PROFILE, body)
    }
    pub fn linkedin_company(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::LINKEDIN_COMPANY, body)
    }
    pub fn linkedin_job(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::LINKEDIN_JOB, body)
    }
    pub fn court_auction(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION, body)
    }
    pub fn court_auction_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_SEARCH, body)
    }
    pub fn court_auction_changes(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_CHANGES, body)
    }
    pub fn court_auction_photos(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_PHOTOS, body)
    }
    pub fn court_auction_docs(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_DOCS, body)
    }
    pub fn court_auction_docs_status(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_DOCS_STATUS, body)
    }
    pub fn court_auction_appraisal(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_APPRAISAL, body)
    }
    pub fn court_auction_appraisal_status(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_APPRAISAL_STATUS, body)
    }
    pub fn court_auction_job(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_JOB, body)
    }
    pub fn court_auction_job_file(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_JOB_FILE, body)
    }
    pub fn bid_notice(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BID_NOTICE, body)
    }
    pub fn bid_award(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BID_AWARD, body)
    }
    pub fn dart_disclosure(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DART_DISCLOSURE, body)
    }
    pub fn dart_company(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DART_COMPANY, body)
    }
    pub fn dart_financials(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DART_FINANCIALS, body)
    }
    pub fn rtms_trade(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::RTMS_TRADE, body)
    }
    pub fn rtms_rent(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::RTMS_RENT, body)
    }
    pub fn registry_doc_verify(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REGISTRY_DOC_VERIFY, body)
    }
    pub fn registry_pdf_parse(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REGISTRY_PDF_PARSE, body)
    }
    pub fn corp_finance(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::CORP_FINANCE, body)
    }
    pub fn building_register(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BUILDING_REGISTER, body)
    }
    pub fn app_reviews(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::APP_REVIEWS, body)
    }
    pub fn vehicle_emission(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VEHICLE_EMISSION, body)
    }
    pub fn exchange_rate(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::EXCHANGE_RATE, body)
    }
    pub fn vehicle_recall(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VEHICLE_RECALL, body)
    }
    pub fn hipass_unpaid(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::HIPASS_UNPAID, body)
    }
    pub fn building_use_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BUILDING_USE_CHECK, body)
    }
    pub fn registry_owner_match(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REGISTRY_OWNER_MATCH, body)
    }
    pub fn registry_secured_rights(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REGISTRY_SECURED_RIGHTS, body)
    }
    pub fn registry_restrictions(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REGISTRY_RESTRICTIONS, body)
    }
    pub fn jeonse_registry_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::JEONSE_REGISTRY_CHECK, body)
    }
    pub fn debarred_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DEBARRED_CHECK, body)
    }
    pub fn vehicle_flood_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VEHICLE_FLOOD_CHECK, body)
    }
    pub fn vehicle_recall_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VEHICLE_RECALL_CHECK, body)
    }
    pub fn used_car_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::USED_CAR_CHECK, body)
    }
    pub fn registry_trust_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REGISTRY_TRUST_CHECK, body)
    }
    pub fn registry_shared_ownership(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REGISTRY_SHARED_OWNERSHIP, body)
    }
    pub fn building_age_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BUILDING_AGE_CHECK, body)
    }
    pub fn biz_active_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_ACTIVE_CHECK, body)
    }
    pub fn biz_ceo_match(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_CEO_MATCH, body)
    }
    pub fn partner_onboarding_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::PARTNER_ONBOARDING_CHECK, body)
    }
    pub fn sale_registry_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::SALE_REGISTRY_CHECK, body)
    }
    pub fn vehicle_tax_calc(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VEHICLE_TAX_CALC, body)
    }
    pub fn geo_standardize(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_STANDARDIZE, body)
    }
    pub fn geo_batch_geocode(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_BATCH_GEOCODE, body)
    }
    pub fn geo_reverse(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_REVERSE, body)
    }
    pub fn geo_address_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_ADDRESS_SEARCH, body)
    }
    pub fn geo_place_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_PLACE_SEARCH, body)
    }
    pub fn geo_admin_code(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_ADMIN_CODE, body)
    }
    pub fn geo_compare_address(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_COMPARE_ADDRESS, body)
    }
    pub fn geo_measure(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_MEASURE, body)
    }
    pub fn geo_geojson_analyze(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_GEOJSON_ANALYZE, body)
    }
    pub fn geo_address_quality(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_ADDRESS_QUALITY, body)
    }
    pub fn geo_address_autocomplete(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_ADDRESS_AUTOCOMPLETE, body)
    }
    pub fn geo_district_boundary(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_DISTRICT_BOUNDARY, body)
    }
    pub fn geo_neighborhood(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_NEIGHBORHOOD, body)
    }
    pub fn registry_realestate_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REGISTRY_REALESTATE_SEARCH, body)
    }
    pub fn registry_corporate_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REGISTRY_CORPORATE_SEARCH, body)
    }
    pub fn create_registry_realestate_job(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::CREATE_REGISTRY_REALESTATE_JOB, body)
    }
    pub fn create_registry_corporate_job(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::CREATE_REGISTRY_CORPORATE_JOB, body)
    }
    pub fn screenshot(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::SCREENSHOT, body)
    }
    pub fn youtube_metadata(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::YOUTUBE_METADATA, body)
    }
    pub fn youtube_thumbnail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::YOUTUBE_THUMBNAIL, body)
    }
    pub fn youtube_subtitle_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::YOUTUBE_SUBTITLE_LIST, body)
    }
    pub fn youtube_subtitle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::YOUTUBE_SUBTITLE, body)
    }
    pub fn youtube_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::YOUTUBE_SEARCH, body)
    }
    pub fn youtube_channel(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::YOUTUBE_CHANNEL, body)
    }
    pub fn youtube_playlist(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::YOUTUBE_PLAYLIST, body)
    }
    pub fn youtube_hashtag(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::YOUTUBE_HASHTAG, body)
    }
    pub fn youtube_comments(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::YOUTUBE_COMMENTS, body)
    }
    pub fn create_tts_job(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::CREATE_TTS_JOB, body)
    }
    pub fn create_video_job(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::CREATE_VIDEO_JOB, body)
    }
    pub fn html_to_pdf(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::HTML_TO_PDF, body)
    }
    pub fn document_create(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_CREATE, body)
    }
    pub fn document_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_LIST, body)
    }
    pub fn document_get(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_GET, body)
    }
    pub fn document_update(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_UPDATE, body)
    }
    pub fn document_delete(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_DELETE, body)
    }
    pub fn document_ai_write(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_AI_WRITE, body)
    }
    pub fn document_quote(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_QUOTE, body)
    }
    pub fn document_download(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_DOWNLOAD, body)
    }
    pub fn document_quota(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_QUOTA, body)
    }
    pub fn document_template(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_TEMPLATE, body)
    }
    pub fn document_templates(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_TEMPLATES, body)
    }
    pub fn document_assist(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_ASSIST, body)
    }
    pub fn document_review(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_REVIEW, body)
    }
    pub fn document_attachment_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_ATTACHMENT_LIST, body)
    }
    pub fn document_attachment_add(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_ATTACHMENT_ADD, body)
    }
    pub fn document_attachment_remove(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_ATTACHMENT_REMOVE, body)
    }
    pub fn document_download_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_DOWNLOAD_BUNDLE, body)
    }
    pub fn document_download_pdf(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_DOWNLOAD_PDF, body)
    }
    pub fn document_workflow_quote(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_WORKFLOW_QUOTE, body)
    }
    pub fn document_workflow_start(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_WORKFLOW_START, body)
    }
    pub fn document_workflow_get(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_WORKFLOW_GET, body)
    }
    pub fn document_workflow_answer(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_WORKFLOW_ANSWER, body)
    }
    pub fn document_workflow_apply(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_WORKFLOW_APPLY, body)
    }
    pub fn document_workflow_cancel(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_WORKFLOW_CANCEL, body)
    }
    pub fn document_verify(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_VERIFY, body)
    }
    pub fn document_finalize(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCUMENT_FINALIZE, body)
    }
    pub fn form_document(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FORM_DOCUMENT, body)
    }
    pub fn form_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FORM_BUNDLE, body)
    }
    pub fn form_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FORM_LIST, body)
    }
    pub fn form_fields(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FORM_FIELDS, body)
    }
    pub fn form_preview(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FORM_PREVIEW, body)
    }
    pub fn form_ai_fill(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FORM_AI_FILL, body)
    }
    pub fn json_to_excel(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::JSON_TO_EXCEL, body)
    }
    pub fn summarize(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::SUMMARIZE, body)
    }
    pub fn polish(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::POLISH, body)
    }
    pub fn generate_images(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GENERATE_IMAGES, body)
    }
    pub fn request_employment(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_EMPLOYMENT, body)
    }
    pub fn request_personal_income(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PERSONAL_INCOME, body)
    }
    pub fn request_nps_join_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NPS_JOIN_HISTORY, body)
    }
    pub fn request_nps_deduction_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NPS_DEDUCTION_CERT, body)
    }
    pub fn request_nps_career_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NPS_CAREER_HISTORY, body)
    }
    pub fn request_nps_join_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NPS_JOIN_CERT, body)
    }
    pub fn request_nps_career_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NPS_CAREER_CERT, body)
    }
    pub fn request_nps_lump_sum_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NPS_LUMP_SUM_CERT, body)
    }
    pub fn request_nps_rehabilitation_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NPS_REHABILITATION_CERT, body)
    }
    pub fn request_nps_pension_tax_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NPS_PENSION_TAX_CERT, body)
    }
    pub fn request_nps_pension_payment_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NPS_PENSION_PAYMENT_CERT, body)
    }
    pub fn request_nps_member_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NPS_MEMBER_CERT, body)
    }
    pub fn request_nps_paid_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NPS_PAID_CERT, body)
    }
    pub fn request_nps_contribution_unpaid_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NPS_CONTRIBUTION_UNPAID_CERT, body)
    }
    pub fn request_driving_license(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_DRIVING_LICENSE, body)
    }
    pub fn request_driving_license_valid(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_DRIVING_LICENSE_VALID, body)
    }
    pub fn request_health_checkup(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HEALTH_CHECKUP, body)
    }
    pub fn request_cash_receipt_deduction(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_CASH_RECEIPT_DEDUCTION, body)
    }
    pub fn request_tax_return_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_TAX_RETURN_HISTORY, body)
    }
    pub fn request_income_amount_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_INCOME_AMOUNT_CERT, body)
    }
    pub fn request_pension_credit_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PENSION_CREDIT_CERT, body)
    }
    pub fn request_fact_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_FACT_CERT, body)
    }
    pub fn request_tax_clearance_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_TAX_CLEARANCE_CERT, body)
    }
    pub fn request_income_cert_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_INCOME_CERT_BUNDLE, body)
    }
    pub fn request_business_cert_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_BUSINESS_CERT_BUNDLE, body)
    }
    pub fn request_business_registration_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_BUSINESS_REGISTRATION_CERT, body)
    }
    pub fn request_vat_tax_base_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_VAT_TAX_BASE_CERT, body)
    }
    pub fn request_financial_statement_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_FINANCIAL_STATEMENT_CERT, body)
    }
    pub fn request_closure_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_CLOSURE_CERT, body)
    }
    pub fn request_resident_registration(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_RESIDENT_REGISTRATION, body)
    }
    pub fn request_resident_registration_cho(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_RESIDENT_REGISTRATION_CHO, body)
    }
    pub fn request_gov24_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_GOV24_BUNDLE, body)
    }
    pub fn request_vehicle_register_doc(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_VEHICLE_REGISTER_DOC, body)
    }
    pub fn request_nps_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NPS_BUNDLE, body)
    }
    pub fn request_hometax_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HOMETAX_BUNDLE, body)
    }
    pub fn request_hometax_biz_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HOMETAX_BIZ_BUNDLE, body)
    }
    pub fn request_efine_license_info(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_EFINE_LICENSE_INFO, body)
    }
    pub fn request_efine_penalty_points(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_EFINE_PENALTY_POINTS, body)
    }
    pub fn request_efine_license_suspension(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_EFINE_LICENSE_SUSPENSION, body)
    }
    pub fn request_efine_license_incapacity(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_EFINE_LICENSE_INCAPACITY, body)
    }
    pub fn request_efine_international_license(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_EFINE_INTERNATIONAL_LICENSE, body)
    }
    pub fn request_efine_muin_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_EFINE_MUIN_LIST, body)
    }
    pub fn request_efine_fine_unpaid(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_EFINE_FINE_UNPAID, body)
    }
    pub fn request_efine_fine_paid(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_EFINE_FINE_PAID, body)
    }
    pub fn request_efine_penalty_unpaid(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_EFINE_PENALTY_UNPAID, body)
    }
    pub fn request_efine_penalty_paid(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_EFINE_PENALTY_PAID, body)
    }
    pub fn request_efine_violation_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_EFINE_VIOLATION_CHECK, body)
    }
    pub fn request_efine_accident_confirm(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_EFINE_ACCIDENT_CONFIRM, body)
    }
    pub fn request_efine_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_EFINE_BUNDLE, body)
    }
    pub fn request_employment_insurance_burden(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_EMPLOYMENT_INSURANCE_BURDEN, body)
    }
    pub fn request_gwangju_water_bill(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_GWANGJU_WATER_BILL, body)
    }
    pub fn request_tech_cert_verify(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_TECH_CERT_VERIFY, body)
    }
    pub fn request_social_insurance_workplace(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SOCIAL_INSURANCE_WORKPLACE, body)
    }
    pub fn request_nhis_premium_status(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NHIS_PREMIUM_STATUS, body)
    }
    pub fn request_accident_free7y(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_ACCIDENT_FREE7Y, body)
    }
    pub fn request_franchise_sales_total(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_FRANCHISE_SALES_TOTAL, body)
    }
    pub fn request_biz_purchase_total(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_BIZ_PURCHASE_TOTAL, body)
    }
    pub fn request_consumer_usage_total(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_CONSUMER_USAGE_TOTAL, body)
    }
    pub fn request_standard_pay_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_STANDARD_PAY_HISTORY, body)
    }
    pub fn request_passport_status(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PASSPORT_STATUS, body)
    }
    pub fn request_passport_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PASSPORT_HISTORY, body)
    }
    pub fn web_scrape(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_SCRAPE, body)
    }
    pub fn web_reader(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_READER, body)
    }
    pub fn web_map(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_MAP, body)
    }
    pub fn web_links(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_LINKS, body)
    }
    pub fn web_metadata(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_METADATA, body)
    }
    pub fn web_sitemap(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_SITEMAP, body)
    }
    pub fn web_parse_pdf(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_PARSE_PDF, body)
    }
    pub fn web_diff(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_DIFF, body)
    }
    pub fn web_extract(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_EXTRACT, body)
    }
    pub fn web_site_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_SITE_SEARCH, body)
    }
    pub fn web_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_SEARCH, body)
    }
    pub fn web_crawl(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_CRAWL, body)
    }
    pub fn web_batch_scrape(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_BATCH_SCRAPE, body)
    }
    pub fn price_watch(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::PRICE_WATCH, body)
    }
    pub fn subsidy_program(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::SUBSIDY_PROGRAM, body)
    }
    pub fn company_news(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COMPANY_NEWS, body)
    }
    pub fn realestate_news(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REALESTATE_NEWS, body)
    }
    pub fn get_web_job(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GET_WEB_JOB, body)
    }
    pub fn web_llmstxt(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_LLMSTXT, body)
    }
    pub fn web_research(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_RESEARCH, body)
    }
    pub fn firecrawl_scrape(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FIRECRAWL_SCRAPE, body)
    }
    pub fn firecrawl_map(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FIRECRAWL_MAP, body)
    }
    pub fn firecrawl_crawl(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FIRECRAWL_CRAWL, body)
    }
    pub fn firecrawl_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FIRECRAWL_SEARCH, body)
    }
    pub fn firecrawl_batch_scrape(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FIRECRAWL_BATCH_SCRAPE, body)
    }
    pub fn firecrawl_extract(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FIRECRAWL_EXTRACT, body)
    }
    pub fn jina_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::JINA_SEARCH, body)
    }
    pub fn firecrawl_llmstxt(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FIRECRAWL_LLMSTXT, body)
    }
    pub fn firecrawl_deep_research(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FIRECRAWL_DEEP_RESEARCH, body)
    }
    pub fn jina_reader_post(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::JINA_READER_POST, body)
    }
    pub fn jina_deep_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::JINA_DEEP_SEARCH, body)
    }
    pub fn public_price(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::PUBLIC_PRICE, body)
    }
    pub fn court_auction_address(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_ADDRESS, body)
    }
    pub fn court_auction_estimate(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_ESTIMATE, body)
    }
    pub fn court_auction_stats(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_STATS, body)
    }
    pub fn court_auction_market(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_MARKET, body)
    }
    pub fn court_auction_rights(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_RIGHTS, body)
    }
    pub fn court_auction_report(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_REPORT, body)
    }
    pub fn court_auction_ai(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_AI, body)
    }
    pub fn court_auction_bid_calc(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_BID_CALC, body)
    }
    pub fn court_auction_batch(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_BATCH, body)
    }
    pub fn court_auction_brief(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_BRIEF, body)
    }
    pub fn court_auction_recommend(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_RECOMMEND, body)
    }
    pub fn court_auction_compare(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_COMPARE, body)
    }
    pub fn court_auction_investment(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_INVESTMENT, body)
    }
    pub fn court_auction_market_report(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_MARKET_REPORT, body)
    }
    pub fn geocode(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEOCODE, body)
    }
    pub fn biz_search_pro(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_PRO, body)
    }
    pub fn biz_search_marketing(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_MARKETING, body)
    }
    pub fn biz_search_mobile(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_MOBILE, body)
    }
    pub fn biz_search_email(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_EMAIL, body)
    }
    pub fn biz_search_seller(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_SELLER, body)
    }
    pub fn biz_search_fresh(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_FRESH, body)
    }
    pub fn biz_search_closed(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_CLOSED, body)
    }
    pub fn biz_search_food(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_FOOD, body)
    }
    pub fn biz_search_cafe(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_CAFE, body)
    }
    pub fn biz_search_medical(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_MEDICAL, body)
    }
    pub fn biz_search_beauty(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_BEAUTY, body)
    }
    pub fn biz_search_academy(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_ACADEMY, body)
    }
    pub fn biz_search_factory(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_FACTORY, body)
    }
    pub fn biz_search_it(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_IT, body)
    }
    pub fn biz_search_construction(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_CONSTRUCTION, body)
    }
    pub fn biz_search_realty(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_REALTY, body)
    }
    pub fn biz_search_region(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_REGION, body)
    }
    pub fn biz_search_nearby(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_NEARBY, body)
    }
    pub fn biz_search_scale(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_SCALE, body)
    }
    pub fn biz_search_finance(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_FINANCE, body)
    }
    pub fn biz_search_venture(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_VENTURE, body)
    }
    pub fn biz_search_procurement(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_PROCUREMENT, body)
    }
    pub fn biz_search_stats(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH_STATS, body)
    }
    pub fn biz_package_lead(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_PACKAGE_LEAD, body)
    }
    pub fn biz_package_company(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_PACKAGE_COMPANY, body)
    }
    pub fn biz_package_region(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_PACKAGE_REGION, body)
    }
    pub fn biz_bulk_match(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_BULK_MATCH, body)
    }
    pub fn biz_address_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_ADDRESS_HISTORY, body)
    }
    pub fn biz_workforce(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_WORKFORCE, body)
    }
    pub fn biz_bid_profile(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_BID_PROFILE, body)
    }
    pub fn biz_change_feed(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_CHANGE_FEED, body)
    }
    pub fn biz_data_file(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_DATA_FILE, body)
    }
    pub fn vehicle_vin(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VEHICLE_VIN, body)
    }
    pub fn vehicle_maintenance_kit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VEHICLE_MAINTENANCE_KIT, body)
    }
    pub fn ip_intel(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_INTEL, body)
    }
    pub fn request_family_cert_basic(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_FAMILY_CERT_BASIC, body)
    }
    pub fn request_family_cert_family(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_FAMILY_CERT_FAMILY, body)
    }
    pub fn request_family_cert_marriage(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_FAMILY_CERT_MARRIAGE, body)
    }
    pub fn request_family_cert_basic_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_FAMILY_CERT_BASIC_DETAIL, body)
    }
    pub fn request_family_cert_family_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_FAMILY_CERT_FAMILY_DETAIL, body)
    }
    pub fn request_family_cert_marriage_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_FAMILY_CERT_MARRIAGE_DETAIL, body)
    }
    pub fn request_family_cert_adoption(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_FAMILY_CERT_ADOPTION, body)
    }
    pub fn request_family_cert_adoption_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_FAMILY_CERT_ADOPTION_DETAIL, body)
    }
    pub fn request_family_cert_full_adoption(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_FAMILY_CERT_FULL_ADOPTION, body)
    }
    pub fn request_family_cert_full_adoption_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_FAMILY_CERT_FULL_ADOPTION_DETAIL, body)
    }
    pub fn request_nhis_payment_certificate(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NHIS_PAYMENT_CERTIFICATE, body)
    }
    pub fn request_withholding_submit_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WITHHOLDING_SUBMIT_HISTORY, body)
    }
    pub fn request_wage_income_statement(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WAGE_INCOME_STATEMENT, body)
    }
    pub fn request_vehicle_owner_verify(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_VEHICLE_OWNER_VERIFY, body)
    }
    pub fn request_immigration_fact_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IMMIGRATION_FACT_CERT, body)
    }
    pub fn request_nhis_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NHIS_BUNDLE, body)
    }
    pub fn request_family_cert_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_FAMILY_CERT_BUNDLE, body)
    }
    pub fn request_nps_cert_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NPS_CERT_BUNDLE, body)
    }
    pub fn request_nps_insolvency_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NPS_INSOLVENCY_BUNDLE, body)
    }
    pub fn request_pkg_driver_hiring_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_DRIVER_HIRING_CHECK, body)
    }
    pub fn request_pkg_career_verification(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_CAREER_VERIFICATION, body)
    }
    pub fn request_pkg_year_end_tax_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_YEAR_END_TAX_CHECK, body)
    }
    pub fn request_pkg_personal_rehabilitation_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_PERSONAL_REHABILITATION_CHECK, body)
    }
    pub fn request_pkg_business_loan_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_BUSINESS_LOAN_CHECK, body)
    }
    pub fn request_pkg_business_closure_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_BUSINESS_CLOSURE_CHECK, body)
    }
    pub fn request_pkg_rental_eligibility_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_RENTAL_ELIGIBILITY_CHECK, body)
    }
    pub fn request_pkg_traffic_accident_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_TRAFFIC_ACCIDENT_CHECK, body)
    }
    pub fn request_pkg_healthcare_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_HEALTHCARE_CHECK, body)
    }
    pub fn request_pkg_vat_filing_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_VAT_FILING_CHECK, body)
    }
    pub fn request_pkg_franchise_sales_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_FRANCHISE_SALES_CHECK, body)
    }
    pub fn request_pkg_counterparty_docs_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_COUNTERPARTY_DOCS_CHECK, body)
    }
    pub fn vehicle_total_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VEHICLE_TOTAL_CHECK, body)
    }
    pub fn realestate_total_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REALESTATE_TOTAL_CHECK, body)
    }
    pub fn threat_ip_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::THREAT_IP_CHECK, body)
    }
    pub fn threat_wallet_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::THREAT_WALLET_CHECK, body)
    }
    pub fn threat_phone_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::THREAT_PHONE_CHECK, body)
    }
    pub fn threat_ip_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::THREAT_IP_LIST, body)
    }
    pub fn ip_threat(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_THREAT, body)
    }
    pub fn ip_threat_bulk(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_THREAT_BULK, body)
    }
    pub fn ip_threat_feed(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_THREAT_FEED, body)
    }
    pub fn registry_ai_analysis(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REGISTRY_AI_ANALYSIS, body)
    }
    pub fn registry_realestate_ai(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REGISTRY_REALESTATE_AI, body)
    }
    pub fn court_auction_rights_ai_request(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_RIGHTS_AI_REQUEST, body)
    }
    pub fn court_auction_rights_ai_result(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_RIGHTS_AI_RESULT, body)
    }
    pub fn court_auction_rights_ai(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_RIGHTS_AI, body)
    }
    pub fn court_auction_total_ai_request(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_TOTAL_AI_REQUEST, body)
    }
    pub fn court_auction_total_ai_result(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_TOTAL_AI_RESULT, body)
    }
    pub fn court_auction_total_ai(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COURT_AUCTION_TOTAL_AI, body)
    }
    pub fn dart_financial_trend(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DART_FINANCIAL_TREND, body)
    }
    pub fn dart_ownership(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DART_OWNERSHIP, body)
    }
    pub fn dart_company_report(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DART_COMPANY_REPORT, body)
    }
    pub fn registry_risk(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REGISTRY_RISK, body)
    }
    pub fn lease_safety_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::LEASE_SAFETY_CHECK, body)
    }
    pub fn counterparty_compliance_report(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COUNTERPARTY_COMPLIANCE_REPORT, body)
    }
    pub fn naver_rank(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::NAVER_RANK, body)
    }
    pub fn job_postings(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::JOB_POSTINGS, body)
    }
    pub fn hiring_signal(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::HIRING_SIGNAL, body)
    }
    pub fn used_car_price(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::USED_CAR_PRICE, body)
    }
    pub fn car_market_trend(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::CAR_MARKET_TREND, body)
    }
    pub fn apt_school(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::APT_SCHOOL, body)
    }
    pub fn commercial_zone(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::COMMERCIAL_ZONE, body)
    }
    pub fn auction_insight(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::AUCTION_INSIGHT, body)
    }
    pub fn call_api(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::CALL_API, body)
    }
    pub fn request_nhis_premium_arrears_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NHIS_PREMIUM_ARREARS_CHECK, body)
    }
    pub fn request_vehicle_status_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_VEHICLE_STATUS_CHECK, body)
    }
    pub fn request_vehicle_commercial_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_VEHICLE_COMMERCIAL_CHECK, body)
    }
    pub fn request_vehicle_vin_match(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_VEHICLE_VIN_MATCH, body)
    }
    pub fn request_vehicle_inspection_due(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_VEHICLE_INSPECTION_DUE, body)
    }
    pub fn request_vehicle_lien_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_VEHICLE_LIEN_CHECK, body)
    }
    pub fn request_vehicle_tax_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_VEHICLE_TAX_CHECK, body)
    }
    pub fn request_vehicle_insurance_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_VEHICLE_INSURANCE_CHECK, body)
    }
    pub fn request_vehicle_tuning_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_VEHICLE_TUNING_CHECK, body)
    }
    pub fn request_vehicle_total_loss_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_VEHICLE_TOTAL_LOSS_CHECK, body)
    }
    pub fn request_local_tax_arrears_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_LOCAL_TAX_ARREARS_CHECK, body)
    }
    pub fn request_landlord_tax_arrears_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_LANDLORD_TAX_ARREARS_CHECK, body)
    }
    pub fn request_building_owner_match(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_BUILDING_OWNER_MATCH, body)
    }
    pub fn registry_case_status(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REGISTRY_CASE_STATUS, body)
    }
    pub fn sanctions_screening(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::SANCTIONS_SCREENING, body)
    }
    pub fn geo_intel_population(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_INTEL_POPULATION, body)
    }
    pub fn geo_intel_household(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_INTEL_HOUSEHOLD, body)
    }
    pub fn geo_intel_company(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_INTEL_COMPANY, body)
    }
    pub fn geo_intel_boundary(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_INTEL_BOUNDARY, body)
    }
    pub fn geo_intel_transcoord(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_INTEL_TRANSCOORD, body)
    }
    pub fn geo_intel_reverse(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_INTEL_REVERSE, body)
    }
    pub fn geo_intel_living_pop(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_INTEL_LIVING_POP, body)
    }
    pub fn geo_intel_living_pop_district(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_INTEL_LIVING_POP_DISTRICT, body)
    }
    pub fn geo_intel_est_sales(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_INTEL_EST_SALES, body)
    }
    pub fn geo_intel_subway_flow(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_INTEL_SUBWAY_FLOW, body)
    }
    pub fn biz_density(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_DENSITY, body)
    }
    pub fn biz_industry_mix(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_INDUSTRY_MIX, body)
    }
    pub fn biz_open_close(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_OPEN_CLOSE, body)
    }
    pub fn biz_competitors(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_COMPETITORS, body)
    }
    pub fn biz_vacancy_scan(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_VACANCY_SCAN, body)
    }
    pub fn biz_status_lookup(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_STATUS_LOOKUP, body)
    }
    pub fn biz_survival_stats(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SURVIVAL_STATS, body)
    }
    pub fn biz_compare(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_COMPARE, body)
    }
    pub fn biz_heat_grid(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_HEAT_GRID, body)
    }
    pub fn biz_new_stores(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_NEW_STORES, body)
    }
    pub fn auction_location_brief(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::AUCTION_LOCATION_BRIEF, body)
    }
    pub fn building_area_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BUILDING_AREA_CHECK, body)
    }
    pub fn land_zoning_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::LAND_ZONING_CHECK, body)
    }
    pub fn building_seismic_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BUILDING_SEISMIC_CHECK, body)
    }
    pub fn building_parking_elevator_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BUILDING_PARKING_ELEVATOR_CHECK, body)
    }
    pub fn account_holder_match(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::ACCOUNT_HOLDER_MATCH, body)
    }
    pub fn building_profile_autofill(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BUILDING_PROFILE_AUTOFILL, body)
    }
    pub fn biz_invoice_ready(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_INVOICE_READY, body)
    }
    pub fn biz_registry_summary(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_REGISTRY_SUMMARY, body)
    }
    pub fn biz_monthly_sales_estimate(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_MONTHLY_SALES_ESTIMATE, body)
    }
    pub fn web_page_diff_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_PAGE_DIFF_CHECK, body)
    }
    pub fn jeonse_ratio_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::JEONSE_RATIO_CHECK, body)
    }
    pub fn biz_density_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_DENSITY_CHECK, body)
    }
    pub fn vin_decode_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VIN_DECODE_CHECK, body)
    }
    pub fn tire_size_match(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::TIRE_SIZE_MATCH, body)
    }
    pub fn webhook_signature_verify(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEBHOOK_SIGNATURE_VERIFY, body)
    }
    pub fn business_doc_valid(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BUSINESS_DOC_VALID, body)
    }
    pub fn doc_struct_ready(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOC_STRUCT_READY, body)
    }
    pub fn doc_schema_extract(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOC_SCHEMA_EXTRACT, body)
    }
    pub fn contract_clause_extract(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::CONTRACT_CLAUSE_EXTRACT, body)
    }
    pub fn text_translate(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::TEXT_TRANSLATE, body)
    }
    pub fn text_embedding(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::TEXT_EMBEDDING, body)
    }
    pub fn apt_price_trend(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::APT_PRICE_TREND, body)
    }
    pub fn seoul_poptime_report(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::SEOUL_POPTIME_REPORT, body)
    }
    pub fn seoul_pop_compare(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::SEOUL_POP_COMPARE, body)
    }
    pub fn seoul_pop_trend(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::SEOUL_POP_TREND, body)
    }
    pub fn geo_age_structure(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_AGE_STRUCTURE, body)
    }
    pub fn geo_extinction_index(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_EXTINCTION_INDEX, body)
    }
    pub fn seoul_subway_crowd_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::SEOUL_SUBWAY_CROWD_CHECK, body)
    }
    pub fn seoul_pop_evening_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::SEOUL_POP_EVENING_CHECK, body)
    }
    pub fn biz_open_close_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_OPEN_CLOSE_CHECK, body)
    }
    pub fn biz_survival_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SURVIVAL_CHECK, body)
    }
    pub fn biz_vacancy_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_VACANCY_CHECK, body)
    }
    pub fn biz_status_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_STATUS_CHECK, body)
    }
    pub fn biz_area_compare(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_AREA_COMPARE, body)
    }
    pub fn biz_new_stores_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_NEW_STORES_CHECK, body)
    }
    pub fn toll_fare(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::TOLL_FARE, body)
    }
    pub fn charging_station(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::CHARGING_STATION, body)
    }
    pub fn corp_outline_lookup(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::CORP_OUTLINE_LOOKUP, body)
    }
    pub fn biz_license_lookup(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_LICENSE_LOOKUP, body)
    }
    pub fn bid_contract_lookup(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BID_CONTRACT_LOOKUP, body)
    }
    pub fn ip_geo_basic(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_GEO_BASIC, body)
    }
    pub fn ip_geo_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_GEO_DETAIL, body)
    }
    pub fn ip_asn(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_ASN, body)
    }
    pub fn ip_isp(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_ISP, body)
    }
    pub fn ip_domain(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_DOMAIN, body)
    }
    pub fn ip_connection_type(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_CONNECTION_TYPE, body)
    }
    pub fn ip_network(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_NETWORK, body)
    }
    pub fn ip_geo_confidence(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_GEO_CONFIDENCE, body)
    }
    pub fn ip_eu_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_EU_CHECK, body)
    }
    pub fn ip_company(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_COMPANY, body)
    }
    pub fn ip_vpn_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_VPN_CHECK, body)
    }
    pub fn ip_proxy_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_PROXY_CHECK, body)
    }
    pub fn ip_hosting_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_HOSTING_CHECK, body)
    }
    pub fn ip_tor_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_TOR_CHECK, body)
    }
    pub fn ip_anonymous(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_ANONYMOUS, body)
    }
    pub fn ip_risk_score(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_RISK_SCORE, body)
    }
    pub fn ip_region_policy(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_REGION_POLICY, body)
    }
    pub fn ip_bot_likelihood(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_BOT_LIKELIHOOD, body)
    }
    pub fn ip_geo_batch(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_GEO_BATCH, body)
    }
    pub fn image_quote(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IMAGE_QUOTE, body)
    }
    pub fn doc_struct(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOC_STRUCT, body)
    }
    pub fn transfer1won(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::TRANSFER1WON, body)
    }
    pub fn account_realname(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::ACCOUNT_REALNAME, body)
    }
    pub fn bank_code(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BANK_CODE, body)
    }
    pub fn seomin_loan_products(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::SEOMIN_LOAN_PRODUCTS, body)
    }
    pub fn fund_products(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FUND_PRODUCTS, body)
    }
    pub fn disclosure_info(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DISCLOSURE_INFO, body)
    }
    pub fn stock_issuance(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::STOCK_ISSUANCE, body)
    }
    pub fn governance_disclosure(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GOVERNANCE_DISCLOSURE, body)
    }
    pub fn market_other_disclosure(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::MARKET_OTHER_DISCLOSURE, body)
    }
    pub fn retirement_pension_products(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::RETIREMENT_PENSION_PRODUCTS, body)
    }
    pub fn variable_insurance_products(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VARIABLE_INSURANCE_PRODUCTS, body)
    }
    pub fn market_statistics(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::MARKET_STATISTICS, body)
    }
    pub fn derivative_statistics(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DERIVATIVE_STATISTICS, body)
    }
    pub fn trade_fx_rate(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::TRADE_FX_RATE, body)
    }
    pub fn rent_loan_rate(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::RENT_LOAN_RATE, body)
    }
    pub fn rent_loan_rate_by_segment(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::RENT_LOAN_RATE_BY_SEGMENT, body)
    }
    pub fn u_loan_rate(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::U_LOAN_RATE, body)
    }
    pub fn mortgage_sales_by_region(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::MORTGAGE_SALES_BY_REGION, body)
    }
    pub fn corp_financial_statements(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::CORP_FINANCIAL_STATEMENTS, body)
    }
    pub fn loan_interest_rate(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::LOAN_INTEREST_RATE, body)
    }
    pub fn intl_interest_rate(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::INTL_INTEREST_RATE, body)
    }
    pub fn identi_card1(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IDENTI_CARD1, body)
    }
    pub fn identi_card2(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IDENTI_CARD2, body)
    }
    pub fn identi_card3(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IDENTI_CARD3, body)
    }
    pub fn identi_card4(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IDENTI_CARD4, body)
    }
    pub fn identi_card5(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IDENTI_CARD5, body)
    }
    pub fn identi_card_image1(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IDENTI_CARD_IMAGE1, body)
    }
    pub fn identi_card_image2(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IDENTI_CARD_IMAGE2, body)
    }
    pub fn identi_card_image3(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IDENTI_CARD_IMAGE3, body)
    }
    pub fn identi_card_image4(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IDENTI_CARD_IMAGE4, body)
    }
    pub fn identi_card_image5(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IDENTI_CARD_IMAGE5, body)
    }
    pub fn name_rrn_auth(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::NAME_RRN_AUTH, body)
    }
    pub fn payment_card_ocr(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::PAYMENT_CARD_OCR, body)
    }
    pub fn ocr_identi1(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::OCR_IDENTI1, body)
    }
    pub fn ocr_identi2(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::OCR_IDENTI2, body)
    }
    pub fn ocr_identi3(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::OCR_IDENTI3, body)
    }
    pub fn ocr_identi4(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::OCR_IDENTI4, body)
    }
    pub fn ocr_identi5(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::OCR_IDENTI5, body)
    }
    pub fn land_rt_price(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::LAND_RT_PRICE, body)
    }
    pub fn request_pccc(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PCCC, body)
    }
    pub fn get_car_flooding(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GET_CAR_FLOODING, body)
    }
    pub fn get_car_scrap(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GET_CAR_SCRAP, body)
    }
    pub fn vehicle_parts(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VEHICLE_PARTS, body)
    }
    pub fn vehicle_part(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VEHICLE_PART, body)
    }
    pub fn vehicle_part_fit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VEHICLE_PART_FIT, body)
    }
    pub fn email_risk_batch(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::EMAIL_RISK_BATCH, body)
    }
    pub fn check_spam_number(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::CHECK_SPAM_NUMBER, body)
    }
    pub fn info(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::INFO, body)
    }
    pub fn debarred_company(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DEBARRED_COMPANY, body)
    }
    pub fn land_info(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::LAND_INFO, body)
    }
    pub fn tax_cert_verify(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::TAX_CERT_VERIFY, body)
    }
    pub fn tax_invoice_third_party_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::TAX_INVOICE_THIRD_PARTY_CHECK, body)
    }
    pub fn std_price_commercial(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::STD_PRICE_COMMERCIAL, body)
    }
    pub fn building_std_value(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BUILDING_STD_VALUE, body)
    }
    pub fn house_market_value(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::HOUSE_MARKET_VALUE, body)
    }
    pub fn property_trade_cases(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::PROPERTY_TRADE_CASES, body)
    }
    pub fn geo_site_score(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_SITE_SCORE, body)
    }
    pub fn geo_address_cleanup(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GEO_ADDRESS_CLEANUP, body)
    }
    pub fn request_building_register(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_BUILDING_REGISTER, body)
    }
    pub fn request_cash_receipt_issue(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_CASH_RECEIPT_ISSUE, body)
    }
    pub fn request_cash_receipt_cancel(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_CASH_RECEIPT_CANCEL, body)
    }
    pub fn request_cash_receipt_amend(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_CASH_RECEIPT_AMEND, body)
    }
    pub fn request_cash_receipt_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_CASH_RECEIPT_LIST, body)
    }
    pub fn request_income_by_payer(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_INCOME_BY_PAYER, body)
    }
    pub fn request_income_data_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_INCOME_DATA_CHECK, body)
    }
    pub fn request_tax_payment_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_TAX_PAYMENT_HISTORY, body)
    }
    pub fn request_kb_account_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KB_ACCOUNT_LIST, body)
    }
    pub fn request_kb_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KB_TRANSACTION_HISTORY, body)
    }
    pub fn request_kb_biz_account_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KB_BIZ_ACCOUNT_LIST, body)
    }
    pub fn request_kb_biz_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KB_BIZ_TRANSACTION_HISTORY, body)
    }
    pub fn request_ibk_account_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_ACCOUNT_LIST, body)
    }
    pub fn request_ibk_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_TRANSACTION_HISTORY, body)
    }
    pub fn request_ibk_biz_account_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BIZ_ACCOUNT_LIST, body)
    }
    pub fn request_ibk_biz_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BIZ_TRANSACTION_HISTORY, body)
    }
    pub fn request_hana_account_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANA_ACCOUNT_LIST, body)
    }
    pub fn request_hana_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANA_TRANSACTION_HISTORY, body)
    }
    pub fn request_hana_biz_account_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANA_BIZ_ACCOUNT_LIST, body)
    }
    pub fn request_hana_biz_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANA_BIZ_TRANSACTION_HISTORY, body)
    }
    pub fn request_nh_account_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NH_ACCOUNT_LIST, body)
    }
    pub fn request_nh_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NH_TRANSACTION_HISTORY, body)
    }
    pub fn request_kb_account_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KB_ACCOUNT_DETAIL, body)
    }
    pub fn request_kb_biz_account_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KB_BIZ_ACCOUNT_DETAIL, body)
    }
    pub fn request_ibk_account_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_ACCOUNT_DETAIL, body)
    }
    pub fn request_ibk_biz_account_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BIZ_ACCOUNT_DETAIL, body)
    }
    pub fn request_hana_account_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANA_ACCOUNT_DETAIL, body)
    }
    pub fn request_hana_biz_account_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANA_BIZ_ACCOUNT_DETAIL, body)
    }
    pub fn request_nh_account_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NH_ACCOUNT_DETAIL, body)
    }
    pub fn request_kb_transfer_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KB_TRANSFER_LIMIT, body)
    }
    pub fn request_kb_biz_transfer_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KB_BIZ_TRANSFER_LIMIT, body)
    }
    pub fn request_ibk_transfer_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_TRANSFER_LIMIT, body)
    }
    pub fn request_ibk_biz_transfer_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BIZ_TRANSFER_LIMIT, body)
    }
    pub fn request_hana_transfer_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANA_TRANSFER_LIMIT, body)
    }
    pub fn request_hana_biz_transfer_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANA_BIZ_TRANSFER_LIMIT, body)
    }
    pub fn request_nh_transfer_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NH_TRANSFER_LIMIT, body)
    }
    pub fn request_kb_passbook_copy(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KB_PASSBOOK_COPY, body)
    }
    pub fn request_kb_biz_passbook_copy(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KB_BIZ_PASSBOOK_COPY, body)
    }
    pub fn request_ibk_passbook_copy(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_PASSBOOK_COPY, body)
    }
    pub fn request_ibk_biz_passbook_copy(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BIZ_PASSBOOK_COPY, body)
    }
    pub fn request_hana_passbook_copy(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANA_PASSBOOK_COPY, body)
    }
    pub fn request_hana_biz_passbook_copy(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANA_BIZ_PASSBOOK_COPY, body)
    }
    pub fn request_nh_passbook_copy(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NH_PASSBOOK_COPY, body)
    }
    pub fn request_kb_bank_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KB_BANK_BUNDLE, body)
    }
    pub fn request_kb_biz_bank_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KB_BIZ_BANK_BUNDLE, body)
    }
    pub fn request_ibk_bank_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BANK_BUNDLE, body)
    }
    pub fn request_ibk_biz_bank_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BIZ_BANK_BUNDLE, body)
    }
    pub fn request_hana_bank_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANA_BANK_BUNDLE, body)
    }
    pub fn request_hana_biz_bank_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANA_BIZ_BANK_BUNDLE, body)
    }
    pub fn request_shinhan_biz_account_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHAN_BIZ_ACCOUNT_LIST, body)
    }
    pub fn request_shinhan_biz_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHAN_BIZ_TRANSACTION_HISTORY, body)
    }
    pub fn request_shinhan_biz_account_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHAN_BIZ_ACCOUNT_DETAIL, body)
    }
    pub fn request_shinhan_biz_passbook_copy(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHAN_BIZ_PASSBOOK_COPY, body)
    }
    pub fn request_shinhan_biz_bank_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHAN_BIZ_BANK_BUNDLE, body)
    }
    pub fn request_nh_bank_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NH_BANK_BUNDLE, body)
    }
    pub fn request_shinhan_biz_transfer_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHAN_BIZ_TRANSFER_LIMIT, body)
    }
    pub fn request_woori_biz_transfer_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORI_BIZ_TRANSFER_LIMIT, body)
    }
    pub fn request_nh_biz_transfer_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NH_BIZ_TRANSFER_LIMIT, body)
    }
    pub fn request_bccard_biz_card_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_BCCARD_BIZ_CARD_LIMIT, body)
    }
    pub fn request_shinhancard_biz_card_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHANCARD_BIZ_CARD_LIMIT, body)
    }
    pub fn request_hanacard_biz_card_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANACARD_BIZ_CARD_LIMIT, body)
    }
    pub fn request_hana_biz_card_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANA_BIZ_CARD_LIMIT, body)
    }
    pub fn request_woori_biz_card_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORI_BIZ_CARD_LIMIT, body)
    }
    pub fn request_shinhan_biz_card_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHAN_BIZ_CARD_LIMIT, body)
    }
    pub fn request_lottecard_biz_card_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_LOTTECARD_BIZ_CARD_LIST, body)
    }
    pub fn request_lottecard_biz_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_LOTTECARD_BIZ_TRANSACTION_HISTORY, body)
    }
    pub fn request_lottecard_biz_card_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_LOTTECARD_BIZ_CARD_LIMIT, body)
    }
    pub fn request_samsungcard_biz_card_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SAMSUNGCARD_BIZ_CARD_LIST, body)
    }
    pub fn request_samsungcard_biz_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SAMSUNGCARD_BIZ_TRANSACTION_HISTORY, body)
    }
    pub fn request_samsungcard_biz_card_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SAMSUNGCARD_BIZ_CARD_LIMIT, body)
    }
    pub fn request_wooricard_biz_card_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORICARD_BIZ_CARD_LIST, body)
    }
    pub fn request_wooricard_biz_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORICARD_BIZ_TRANSACTION_HISTORY, body)
    }
    pub fn request_wooricard_biz_card_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORICARD_BIZ_CARD_LIMIT, body)
    }
    pub fn request_nhcard_biz_card_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NHCARD_BIZ_CARD_LIST, body)
    }
    pub fn request_nhcard_biz_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NHCARD_BIZ_TRANSACTION_HISTORY, body)
    }
    pub fn request_nhcard_biz_card_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NHCARD_BIZ_CARD_LIMIT, body)
    }
    pub fn request_hyundaicard_biz_card_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HYUNDAICARD_BIZ_CARD_LIST, body)
    }
    pub fn request_hyundaicard_biz_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HYUNDAICARD_BIZ_TRANSACTION_HISTORY, body)
    }
    pub fn request_hyundaicard_biz_card_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HYUNDAICARD_BIZ_CARD_LIMIT, body)
    }
    pub fn request_woori_biz_account_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORI_BIZ_ACCOUNT_LIST, body)
    }
    pub fn request_woori_biz_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORI_BIZ_TRANSACTION_HISTORY, body)
    }
    pub fn request_woori_biz_account_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORI_BIZ_ACCOUNT_DETAIL, body)
    }
    pub fn request_nh_biz_account_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NH_BIZ_ACCOUNT_LIST, body)
    }
    pub fn request_nh_biz_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NH_BIZ_TRANSACTION_HISTORY, body)
    }
    pub fn request_kbcard_biz_card_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KBCARD_BIZ_CARD_LIST, body)
    }
    pub fn request_kbcard_biz_card_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KBCARD_BIZ_CARD_LIMIT, body)
    }
    pub fn request_kbcard_biz_card_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KBCARD_BIZ_CARD_DETAIL, body)
    }
    pub fn request_kbcard_biz_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KBCARD_BIZ_TRANSACTION_HISTORY, body)
    }
    pub fn request_kbcard_biz_transaction_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KBCARD_BIZ_TRANSACTION_DETAIL, body)
    }
    pub fn request_kbcard_biz_statement(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KBCARD_BIZ_STATEMENT, body)
    }
    pub fn request_kbcard_biz_next_payment(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KBCARD_BIZ_NEXT_PAYMENT, body)
    }
    pub fn request_kbcard_biz_overdue(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KBCARD_BIZ_OVERDUE, body)
    }
    pub fn request_kbcard_biz_monthly_usage(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KBCARD_BIZ_MONTHLY_USAGE, body)
    }
    pub fn request_kbcard_biz_slip_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_KBCARD_BIZ_SLIP_HISTORY, body)
    }
    pub fn request_hanacard_biz_statement(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANACARD_BIZ_STATEMENT, body)
    }
    pub fn request_hanacard_biz_next_payment(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANACARD_BIZ_NEXT_PAYMENT, body)
    }
    pub fn request_hanacard_biz_overdue(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANACARD_BIZ_OVERDUE, body)
    }
    pub fn request_hanacard_biz_monthly_usage(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANACARD_BIZ_MONTHLY_USAGE, body)
    }
    pub fn request_hanacard_biz_slip_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANACARD_BIZ_SLIP_HISTORY, body)
    }
    pub fn request_shinhancard_biz_statement(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHANCARD_BIZ_STATEMENT, body)
    }
    pub fn request_shinhancard_biz_next_payment(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHANCARD_BIZ_NEXT_PAYMENT, body)
    }
    pub fn request_shinhancard_biz_overdue(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHANCARD_BIZ_OVERDUE, body)
    }
    pub fn request_shinhancard_biz_monthly_usage(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHANCARD_BIZ_MONTHLY_USAGE, body)
    }
    pub fn request_shinhancard_biz_slip_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHANCARD_BIZ_SLIP_HISTORY, body)
    }
    pub fn request_lottecard_biz_statement(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_LOTTECARD_BIZ_STATEMENT, body)
    }
    pub fn request_lottecard_biz_next_payment(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_LOTTECARD_BIZ_NEXT_PAYMENT, body)
    }
    pub fn request_lottecard_biz_overdue(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_LOTTECARD_BIZ_OVERDUE, body)
    }
    pub fn request_lottecard_biz_monthly_usage(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_LOTTECARD_BIZ_MONTHLY_USAGE, body)
    }
    pub fn request_lottecard_biz_slip_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_LOTTECARD_BIZ_SLIP_HISTORY, body)
    }
    pub fn request_wooricard_biz_statement(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORICARD_BIZ_STATEMENT, body)
    }
    pub fn request_wooricard_biz_next_payment(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORICARD_BIZ_NEXT_PAYMENT, body)
    }
    pub fn request_wooricard_biz_overdue(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORICARD_BIZ_OVERDUE, body)
    }
    pub fn request_wooricard_biz_monthly_usage(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORICARD_BIZ_MONTHLY_USAGE, body)
    }
    pub fn request_wooricard_biz_slip_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORICARD_BIZ_SLIP_HISTORY, body)
    }
    pub fn request_nhcard_biz_statement(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NHCARD_BIZ_STATEMENT, body)
    }
    pub fn request_nhcard_biz_next_payment(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NHCARD_BIZ_NEXT_PAYMENT, body)
    }
    pub fn request_nhcard_biz_overdue(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NHCARD_BIZ_OVERDUE, body)
    }
    pub fn request_nhcard_biz_monthly_usage(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NHCARD_BIZ_MONTHLY_USAGE, body)
    }
    pub fn request_nhcard_biz_slip_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NHCARD_BIZ_SLIP_HISTORY, body)
    }
    pub fn request_hanacard_biz_transaction_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANACARD_BIZ_TRANSACTION_DETAIL, body)
    }
    pub fn request_shinhancard_biz_transaction_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHANCARD_BIZ_TRANSACTION_DETAIL, body)
    }
    pub fn request_lottecard_biz_transaction_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_LOTTECARD_BIZ_TRANSACTION_DETAIL, body)
    }
    pub fn request_wooricard_biz_transaction_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORICARD_BIZ_TRANSACTION_DETAIL, body)
    }
    pub fn request_nhcard_biz_transaction_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NHCARD_BIZ_TRANSACTION_DETAIL, body)
    }
    pub fn request_bccard_biz_transaction_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_BCCARD_BIZ_TRANSACTION_DETAIL, body)
    }
    pub fn request_wetax_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WETAX_HISTORY, body)
    }
    pub fn request_nh_biz_account_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NH_BIZ_ACCOUNT_DETAIL, body)
    }
    pub fn request_nh_biz_passbook_copy(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NH_BIZ_PASSBOOK_COPY, body)
    }
    pub fn request_woori_biz_passbook_copy(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORI_BIZ_PASSBOOK_COPY, body)
    }
    pub fn request_nh_biz_foreign_account_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NH_BIZ_FOREIGN_ACCOUNT_LIST, body)
    }
    pub fn request_nh_biz_loan_account_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NH_BIZ_LOAN_ACCOUNT_LIST, body)
    }
    pub fn request_woori_biz_foreign_account_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORI_BIZ_FOREIGN_ACCOUNT_LIST, body)
    }
    pub fn request_woori_biz_loan_account_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORI_BIZ_LOAN_ACCOUNT_LIST, body)
    }
    pub fn request_nh_biz_bank_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_NH_BIZ_BANK_BUNDLE, body)
    }
    pub fn request_woori_biz_bank_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORI_BIZ_BANK_BUNDLE, body)
    }
    pub fn request_bccard_biz_card_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_BCCARD_BIZ_CARD_LIST, body)
    }
    pub fn request_bccard_biz_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_BCCARD_BIZ_TRANSACTION_HISTORY, body)
    }
    pub fn request_shinhancard_biz_card_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHANCARD_BIZ_CARD_LIST, body)
    }
    pub fn request_shinhancard_biz_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHANCARD_BIZ_TRANSACTION_HISTORY, body)
    }
    pub fn request_pkg_corporate_loan_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_CORPORATE_LOAN_CHECK, body)
    }
    pub fn request_pkg_phone_sale_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_PHONE_SALE_CHECK, body)
    }
    pub fn request_pkg_phone_recycle_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_PHONE_RECYCLE_CHECK, body)
    }
    pub fn request_pkg_rental_customer_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_RENTAL_CUSTOMER_CHECK, body)
    }
    pub fn request_pkg_rental_install_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_RENTAL_INSTALL_CHECK, body)
    }
    pub fn request_pkg_seller_onboarding_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_SELLER_ONBOARDING_CHECK, body)
    }
    pub fn request_pkg_rental_biz_check(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PKG_RENTAL_BIZ_CHECK, body)
    }
    pub fn scourt_case(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::SCOURT_CASE, body)
    }
    pub fn request_hana_biz_card_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANA_BIZ_CARD_LIST, body)
    }
    pub fn request_hana_biz_card_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANA_BIZ_CARD_TRANSACTION_HISTORY, body)
    }
    pub fn request_hanacard_biz_card_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANACARD_BIZ_CARD_LIST, body)
    }
    pub fn request_hanacard_biz_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HANACARD_BIZ_TRANSACTION_HISTORY, body)
    }
    pub fn request_shinhan_biz_card_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHAN_BIZ_CARD_LIST, body)
    }
    pub fn request_shinhan_biz_card_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_SHINHAN_BIZ_CARD_TRANSACTION_HISTORY, body)
    }
    pub fn request_woori_biz_card_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_WOORI_BIZ_CARD_LIST, body)
    }
    pub fn request_ibk_biz_card_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BIZ_CARD_LIST, body)
    }
    pub fn request_ibk_biz_card_limit(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BIZ_CARD_LIMIT, body)
    }
    pub fn request_ibk_biz_card_transaction_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BIZ_CARD_TRANSACTION_HISTORY, body)
    }
    pub fn request_ibk_biz_card_transaction_detail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BIZ_CARD_TRANSACTION_DETAIL, body)
    }
    pub fn request_ibk_biz_monthly_usage(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BIZ_MONTHLY_USAGE, body)
    }
    pub fn request_ibk_biz_next_payment(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BIZ_NEXT_PAYMENT, body)
    }
    pub fn request_ibk_biz_statement(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BIZ_STATEMENT, body)
    }
    pub fn request_ibk_biz_overdue(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BIZ_OVERDUE, body)
    }
    pub fn request_ibk_biz_slip_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BIZ_SLIP_HISTORY, body)
    }
    pub fn request_ibk_biz_transit_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_IBK_BIZ_TRANSIT_HISTORY, body)
    }
    pub fn request_local_tax_payment(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_LOCAL_TAX_PAYMENT, body)
    }
    pub fn request_police_penalty(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_POLICE_PENALTY, body)
    }
    pub fn request_mortgage_loan(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_MORTGAGE_LOAN, body)
    }
    pub fn request_housing_refund_balance(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HOUSING_REFUND_BALANCE, body)
    }
    pub fn request_housing_pension_balance(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HOUSING_PENSION_BALANCE, body)
    }
    pub fn request_housing_loan_stage(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HOUSING_LOAN_STAGE, body)
    }
    pub fn request_mortgage_application(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_MORTGAGE_APPLICATION, body)
    }
    pub fn request_parking_fine_target(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_PARKING_FINE_TARGET, body)
    }
    pub fn request_confirm_verify(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_CONFIRM_VERIFY, body)
    }
    pub fn request_power_bill(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_POWER_BILL, body)
    }
    pub fn request_military_service_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_MILITARY_SERVICE_CERT, body)
    }
    pub fn request_driver_career_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_DRIVER_CAREER_CERT, body)
    }
    pub fn request_local_tax_clearance_cert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_LOCAL_TAX_CLEARANCE_CERT, body)
    }
    pub fn request_building_register_cho(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_BUILDING_REGISTER_CHO, body)
    }
    pub fn request_land_register(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_LAND_REGISTER, body)
    }
    pub fn request_cadastral_map(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_CADASTRAL_MAP, body)
    }
    pub fn request_forest_map(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_FOREST_MAP, body)
    }
    pub fn request_tax_return_pdf(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_TAX_RETURN_PDF, body)
    }
    pub fn request_business_sales(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_BUSINESS_SALES, body)
    }
    pub fn request_business_purchase(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_BUSINESS_PURCHASE, body)
    }
    pub fn request_etax_sales_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_ETAX_SALES_LIST, body)
    }
    pub fn request_etax_purchase_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_ETAX_PURCHASE_LIST, body)
    }
    pub fn request_etax_sales_summary(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_ETAX_SALES_SUMMARY, body)
    }
    pub fn request_etax_purchase_summary(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_ETAX_PURCHASE_SUMMARY, body)
    }
    pub fn request_etax_stats(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_ETAX_STATS, body)
    }
    pub fn request_etax_client_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_ETAX_CLIENT_LIST, body)
    }
    pub fn request_etax_item_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_ETAX_ITEM_LIST, body)
    }
    pub fn request_etax_issue(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_ETAX_ISSUE, body)
    }
    pub fn request_etax_amend(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_ETAX_AMEND, body)
    }
    pub fn request_etax_status(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_ETAX_STATUS, body)
    }
    pub fn request_vehicle_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_VEHICLE_HISTORY, body)
    }
    pub fn request_income_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_INCOME_BUNDLE, body)
    }
    pub fn request_tax_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_TAX_BUNDLE, body)
    }
    pub fn request_housing_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_HOUSING_BUNDLE, body)
    }
    pub fn request_license_bundle(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REQUEST_LICENSE_BUNDLE, body)
    }
    pub fn kras_report_jobs_create(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::KRAS_REPORT_JOBS_CREATE, body)
    }
    pub fn kras_report_jobs_status(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::KRAS_REPORT_JOBS_STATUS, body)
    }
    pub fn kras_report_jobs_pdf(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::KRAS_REPORT_JOBS_PDF, body)
    }
    pub fn iros_monitor_register(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IROS_MONITOR_REGISTER, body)
    }
    pub fn iros_monitor_status(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IROS_MONITOR_STATUS, body)
    }
    pub fn iros_monitor_changed(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IROS_MONITOR_CHANGED, body)
    }
    pub fn iros_monitor_list(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IROS_MONITOR_LIST, body)
    }
    pub fn biz_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BIZ_SEARCH, body)
    }
    pub fn reverse_ip(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REVERSE_IP, body)
    }
    pub fn ip_history(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IP_HISTORY, body)
    }
    pub fn url_html(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::URL_HTML, body)
    }
    pub fn url_similarity(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::URL_SIMILARITY, body)
    }
    pub fn google_lens_search(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GOOGLE_LENS_SEARCH, body)
    }
    pub fn crawl_youtube(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::CRAWL_YOUTUBE, body)
    }
    pub fn url_to_markdown(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::URL_TO_MARKDOWN, body)
    }
    pub fn web_capture_extract(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WEB_CAPTURE_EXTRACT, body)
    }
    pub fn stt(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::STT, body)
    }
    pub fn voice_change(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VOICE_CHANGE, body)
    }
    pub fn face_blur(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FACE_BLUR, body)
    }
    pub fn pdf_to_docx(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::PDF_TO_DOCX, body)
    }
    pub fn pdf_to_image(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::PDF_TO_IMAGE, body)
    }
    pub fn pdf_merge(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::PDF_MERGE, body)
    }
    pub fn docx_to_pdf(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DOCX_TO_PDF, body)
    }
    pub fn file_convert(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FILE_CONVERT, body)
    }
    pub fn hwp_to_pdf(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::HWP_TO_PDF, body)
    }
    pub fn file_to_markdown(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FILE_TO_MARKDOWN, body)
    }
    pub fn file_convert_formats(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FILE_CONVERT_FORMATS, body)
    }
    pub fn base64_to_image(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::BASE64_TO_IMAGE, body)
    }
    pub fn set_watermark(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::SET_WATERMARK, body)
    }
    pub fn get_watermark(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::GET_WATERMARK, body)
    }
    pub fn draw_watermark_pdf(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DRAW_WATERMARK_PDF, body)
    }
    pub fn draw_watermark_image(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::DRAW_WATERMARK_IMAGE, body)
    }
    pub fn remove_watermark_image(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REMOVE_WATERMARK_IMAGE, body)
    }
    pub fn remove_watermark_pdf(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REMOVE_WATERMARK_PDF, body)
    }
    pub fn remove_watermark_video(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::REMOVE_WATERMARK_VIDEO, body)
    }
    pub fn nsfw_detection(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::NSFW_DETECTION, body)
    }
    pub fn image_similarity(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IMAGE_SIMILARITY, body)
    }
    pub fn video_to_mp3(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::VIDEO_TO_MP3, body)
    }
    pub fn extract_video_thumbnail(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::EXTRACT_VIDEO_THUMBNAIL, body)
    }
    pub fn word_cloud(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::WORD_CLOUD, body)
    }
    pub fn face_detection(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::FACE_DETECTION, body)
    }
    pub fn kyc_verify(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::KYC_VERIFY, body)
    }
    pub fn llm_models(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::LLM_MODELS, body)
    }
    pub fn llm_chat(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::LLM_CHAT, body)
    }
    pub fn image_batch_status(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IMAGE_BATCH_STATUS, body)
    }
    pub fn image_batch_result(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::IMAGE_BATCH_RESULT, body)
    }
    pub fn llm_sessions(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::LLM_SESSIONS, body)
    }
    pub fn text_pronunciation(&self, body: &Body) -> Result<Response, Error> {
        self.call(&services::TEXT_PRONUNCIATION, body)
    }
}
