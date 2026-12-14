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
}
