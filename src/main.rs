use eframe::{self, egui, App, Frame};
use egui::{Button, CentralPanel, ComboBox, Context, ScrollArea, TextEdit, Ui};
use quick_xml::de::from_str;
use serde::Deserialize;

#[derive(Deserialize, Debug, Default)]
struct Onix {
    #[serde(rename = "Product", default)]
    products: Vec<Product>,
}

#[derive(Deserialize, Debug, Default)]
struct Product {
    #[serde(rename = "DescriptiveDetail", default)]
    descriptive_detail: DescriptiveDetail,
    #[serde(rename = "PublishingDetail", default)]
    publishing_detail: PublishingDetail,
}

#[derive(Deserialize, Debug, Default)]
struct DescriptiveDetail {
    #[serde(rename = "TitleDetail", default)]
    title_detail: TitleDetail,
    #[serde(rename = "Contributor", default)]
    contributors: Vec<Contributor>,
    #[serde(rename = "Language", default)]
    languages: Vec<Language>,
    #[serde(rename = "ProductForm", default)]
    product_form: String,
    #[serde(rename = "Subject", default)]
    subjects: Vec<Subject>,
}

#[derive(Deserialize, Debug, Default)]
struct Subject {
    #[serde(rename = "SubjectSchemeIdentifier", default)]
    subject_scheme_identifier: String,
    #[serde(rename = "SubjectCode", default)]
    subject_code: String,
}

#[derive(Deserialize, Debug, Default)]
struct Language {
    #[serde(rename = "LanguageCode", default)]
    language_code: String,
}

#[derive(Deserialize, Debug, Default)]
struct PublishingDetail {
    #[serde(rename = "Publisher", default)]
    publisher: Publisher,
    #[serde(rename = "PublishingDate", default)]
    publishing_date: PublishingDate,
}

#[derive(Deserialize, Debug, Default)]
struct Publisher {
    #[serde(rename = "PublisherName", default)]
    publisher_name: String,
}

#[derive(Deserialize, Debug, Default)]
struct PublishingDate {
    #[serde(rename = "Date", default)]
    date: String,
}

#[derive(Deserialize, Debug, Default)]
struct TitleDetail {
    #[serde(rename = "TitleElement", default)]
    title_element: TitleElement,
}

#[derive(Deserialize, Debug, Default)]
struct TitleElement {
    #[serde(rename = "TitleText", default)]
    title_text: String,
}

#[derive(Deserialize, Debug, Default)]
struct Contributor {
    #[serde(rename = "PersonNameInverted", default)]
    person_name_inverted: String,
}

#[derive(PartialEq, Debug, Clone, Copy)]
enum Stan {
    Nowy,
    JakNowy,
    BardzoDobry,
    Dobry,
    Dostateczny,
}

impl Default for Stan {
    fn default() -> Self {
        Stan::Nowy
    }
}

impl Stan {
    fn as_str(&self) -> &'static str {
        match self {
            Stan::Nowy => "nowy",
            Stan::JakNowy => "jak nowy",
            Stan::BardzoDobry => "bardzo dobry",
            Stan::Dobry => "dobry",
            Stan::Dostateczny => "dostateczny",
        }
    }
}

#[derive(PartialEq, Debug, Clone, Copy)]
enum Oprawa {
    Miekka,
    Twarda,
    Inna,
}

impl Default for Oprawa {
    fn default() -> Self {
        Oprawa::Inna
    }
}

impl Oprawa {
    fn from_onix(code: &str) -> Self {
        match code {
            "BC" => Oprawa::Miekka,
            "BB" => Oprawa::Twarda,
            _ => Oprawa::Inna,
        }
    }

    fn as_str(&self) -> &'static str {
        match self {
            Oprawa::Miekka => "miękka",
            Oprawa::Twarda => "twarda",
            Oprawa::Inna => "inna",
        }
    }
}

#[derive(PartialEq, Debug, Clone, Copy)]
enum OkladkaStan {
    BezUszkodzen,
    LekkoZagieteRogi,
    Przetarcia,
}
impl Default for OkladkaStan {
    fn default() -> Self {
        OkladkaStan::BezUszkodzen
    }
}
impl OkladkaStan {
    fn as_str(&self) -> &'static str {
        match self {
            OkladkaStan::BezUszkodzen => "bez uszkodzeń",
            OkladkaStan::LekkoZagieteRogi => "lekko zagięte rogi",
            OkladkaStan::Przetarcia => "przetarcia",
        }
    }
}

#[derive(PartialEq, Debug, Clone, Copy)]
enum GrzbietStan {
    Caly,
    LekkoPekniety,
}
impl Default for GrzbietStan {
    fn default() -> Self {
        GrzbietStan::Caly
    }
}
impl GrzbietStan {
    fn as_str(&self) -> &'static str {
        match self {
            GrzbietStan::Caly => "cały",
            GrzbietStan::LekkoPekniety => "lekko pęknięty",
        }
    }
}

#[derive(PartialEq, Debug, Clone, Copy)]
enum BrzegiStronStan {
    Czyste,
    DrobnePrzybrudzenia,
}
impl Default for BrzegiStronStan {
    fn default() -> Self {
        BrzegiStronStan::Czyste
    }
}
impl BrzegiStronStan {
    fn as_str(&self) -> &'static str {
        match self {
            BrzegiStronStan::Czyste => "czyste",
            BrzegiStronStan::DrobnePrzybrudzenia => "drobne przybrudzenia",
        }
    }
}

#[derive(PartialEq, Debug, Clone, Copy)]
enum WnetrzeStan {
    BrakNotatek,
    PojedynczeOlowkiem,
    WielePodkreslen,
}
impl Default for WnetrzeStan {
    fn default() -> Self {
        WnetrzeStan::BrakNotatek
    }
}
impl WnetrzeStan {
    fn as_str(&self) -> &'static str {
        match self {
            WnetrzeStan::BrakNotatek => "brak notatek",
            WnetrzeStan::PojedynczeOlowkiem => "pojedyncze ołówkiem",
            WnetrzeStan::WielePodkreslen => "wiele podkreśleń",
        }
    }
}

#[derive(PartialEq, Debug, Clone, Copy)]
enum PieczatkiPodpisyStan {
    Brak,
    Jest,
}
impl Default for PieczatkiPodpisyStan {
    fn default() -> Self {
        PieczatkiPodpisyStan::Brak
    }
}
impl PieczatkiPodpisyStan {
    fn as_str(&self) -> &'static str {
        match self {
            PieczatkiPodpisyStan::Brak => "brak",
            PieczatkiPodpisyStan::Jest => "jest",
        }
    }
}

#[derive(PartialEq, Debug, Clone, Copy)]
enum StronyBrakujaceLuzneStan {
    Nie,
    Tak,
}
impl Default for StronyBrakujaceLuzneStan {
    fn default() -> Self {
        StronyBrakujaceLuzneStan::Nie
    }
}
impl StronyBrakujaceLuzneStan {
    fn as_str(&self) -> &'static str {
        match self {
            StronyBrakujaceLuzneStan::Nie => "nie",
            StronyBrakujaceLuzneStan::Tak => "tak",
        }
    }
}

struct MyApp {
    isbn: String,
    book_title: String,
    book_author: String,
    publisher: String,
    publication_year: String,
    language: String,
    binding: Oprawa,
    men_number: String,
    subject: String,
    class_level: String,
    condition: Stan,
    okladka_stan: OkladkaStan,
    grzbiet_stan: GrzbietStan,
    brzegi_stron_stan: BrzegiStronStan,
    wnetrze_stan: WnetrzeStan,
    wnetrze_czym: String,
    pieczatki_podpisy_stan: PieczatkiPodpisyStan,
    pieczatki_podpisy_gdzie: String,
    strony_brakujace_luzne_stan: StronyBrakujaceLuzneStan,
    strony_brakujace_luzne_ktore: String,
    generated_description: String,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            isbn: String::new(),
            book_title: String::new(),
            book_author: String::new(),
            publisher: String::new(),
            publication_year: String::new(),
            language: String::new(),
            binding: Oprawa::default(),
            men_number: String::new(),
            subject: String::new(),
            class_level: String::new(),
            condition: Stan::default(),
            okladka_stan: OkladkaStan::default(),
            grzbiet_stan: GrzbietStan::default(),
            brzegi_stron_stan: BrzegiStronStan::default(),
            wnetrze_stan: WnetrzeStan::default(),
            wnetrze_czym: String::new(),
            pieczatki_podpisy_stan: PieczatkiPodpisyStan::default(),
            pieczatki_podpisy_gdzie: String::new(),
            strony_brakujace_luzne_stan: StronyBrakujaceLuzneStan::default(),
            strony_brakujace_luzne_ktore: String::new(),
            generated_description: String::new(),
        }
    }
}

impl MyApp {
    fn generate_description(&self) -> String {
        let wnetrze_details =
            if self.wnetrze_stan == WnetrzeStan::WielePodkreslen && !self.wnetrze_czym.is_empty() {
                format!(" – czym: {}", self.wnetrze_czym)
            } else {
                "".to_string()
            };

        let pieczatki_details = if self.pieczatki_podpisy_stan == PieczatkiPodpisyStan::Jest
            && !self.pieczatki_podpisy_gdzie.is_empty()
        {
            format!(" – gdzie: {}", self.pieczatki_podpisy_gdzie)
        } else {
            "".to_string()
        };

        let strony_details = if self.strony_brakujace_luzne_stan == StronyBrakujaceLuzneStan::Tak
            && !self.strony_brakujace_luzne_ktore.is_empty()
        {
            format!(" – które: {}", self.strony_brakujace_luzne_ktore)
        } else {
            "".to_string()
        };

        format!(
            "Tytuł: {}\n\
             Autor/Autorzy: {}\n\
             Wydawnictwo: {}\n\
             Numer dopuszczenia MEN: {}\n\
             Przedmiot i poziom: {}\n\
             Klasa/Rocznik: {}\n\
             Wydanie i rok: {}\n\
             ISBN: {}\n\
             Oprawa: {}\n\
             Stan egzemplarza:\n\
             – {}\n\
             – okładka: {}\n\
             – grzbiet: {}\n\
             – brzegi stron: {}\n\
             – wnętrze: {}{}\n\
             – pieczątki/podpisy: {}{}\n\
             – strony brakujące/luźne: {}{}\n\
             Wysyłka:\n\
             – wysyłka tego samego dnia przy zamówieniach i płatnościach zaksięgowanych do 19:00 (dni robocze)\n\
             – metody i orientacyjne koszty:  Podane przez OLX \n\
             – łączenie przesyłek: Tak\n\
             – numer nadania wysyłam po wysyłce\n\
             Płatność:\n\
             – OLX Przesyłka / przelew / BLIK \n\
             Kontakt:\n\
             – preferowany kontakt: OLX wiadomości\n\
             – proszę o podanie: tytuł podręcznika, forma wysyłki",
            self.book_title,
            self.book_author,
            self.publisher,
            self.men_number,
            self.subject,
            self.class_level,
            self.publication_year,
            self.isbn,
            self.binding.as_str(),
            self.condition.as_str(),
            self.okladka_stan.as_str(),
            self.grzbiet_stan.as_str(),
            self.brzegi_stron_stan.as_str(),
            self.wnetrze_stan.as_str(),
            wnetrze_details,
            self.pieczatki_podpisy_stan.as_str(),
            pieczatki_details,
            self.strony_brakujace_luzne_stan.as_str(),
            strony_details
        )
    }
}

impl App for MyApp {
    fn update(&mut self, ctx: &Context, _frame: &mut Frame) {
        CentralPanel::default().show(ctx, |ui: &mut Ui| {
            ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Generator Opisów");

                ui.horizontal(|ui| {
                    ui.label("ISBN:");
                    ui.add(TextEdit::singleline(&mut self.isbn));
                });

                if ui.add(Button::new("Pobierz dane")).clicked() {
                    if let Ok(onix) = fetch_book_data(&self.isbn) {
                        if let Some(product) = onix.products.get(0) {
                            self.book_title = product
                                .descriptive_detail
                                .title_detail
                                .title_element
                                .title_text
                                .clone();

                            self.book_author = product
                                .descriptive_detail
                                .contributors
                                .iter()
                                .map(|c| c.person_name_inverted.clone())
                                .collect::<Vec<String>>()
                                .join(", ");

                            self.publisher =
                                product.publishing_detail.publisher.publisher_name.clone();

                            if let Some(date) =
                                product.publishing_detail.publishing_date.date.get(0..4)
                            {
                                self.publication_year = date.to_string();
                            }

                            if let Some(lang) = product.descriptive_detail.languages.get(0) {
                                self.language = lang.language_code.clone();
                            }

                            self.binding =
                                Oprawa::from_onix(&product.descriptive_detail.product_form);

                            if let Some(subject) = product
                                .descriptive_detail
                                .subjects
                                .iter()
                                .find(|s| s.subject_scheme_identifier == "20")
                            {
                                self.subject = subject.subject_code.clone();
                            }
                        }
                    }
                }

                ui.separator();

                ui.horizontal(|ui| {
                    ui.label("Tytuł:");
                    ui.add(TextEdit::singleline(&mut self.book_title));
                });
                ui.horizontal(|ui| {
                    ui.label("Autor:");
                    ui.add(TextEdit::singleline(&mut self.book_author));
                });
                ui.horizontal(|ui| {
                    ui.label("Wydawnictwo:");
                    ui.add(TextEdit::singleline(&mut self.publisher));
                });
                ui.horizontal(|ui| {
                    ui.label("Rok wydania:");
                    ui.add(TextEdit::singleline(&mut self.publication_year));
                });
                ui.horizontal(|ui| {
                    ui.label("Język:");
                    ui.add(TextEdit::singleline(&mut self.language));
                });
                ui.horizontal(|ui| {
                    ui.label("Oprawa:");
                    ComboBox::from_id_source("oprawa_combo")
                        .selected_text(self.binding.as_str())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.binding, Oprawa::Miekka, "miękka");
                            ui.selectable_value(&mut self.binding, Oprawa::Twarda, "twarda");
                            ui.selectable_value(&mut self.binding, Oprawa::Inna, "inna");
                        });
                });
                ui.horizontal(|ui| {
                    ui.label("Numer dopuszczenia MEN:");
                    ui.add(TextEdit::singleline(&mut self.men_number));
                });
                ui.horizontal(|ui| {
                    ui.label("Przedmiot i poziom:");
                    ui.add(TextEdit::singleline(&mut self.subject));
                });
                ui.horizontal(|ui| {
                    ui.label("Klasa/Rocznik:");
                    ui.add(TextEdit::singleline(&mut self.class_level));
                });
                ui.horizontal(|ui| {
                    ui.label("Stan egzemplarza:");
                    ComboBox::from_id_source("stan_combo")
                        .selected_text(self.condition.as_str())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.condition, Stan::Nowy, "nowy");
                            ui.selectable_value(&mut self.condition, Stan::JakNowy, "jak nowy");
                            ui.selectable_value(
                                &mut self.condition,
                                Stan::BardzoDobry,
                                "bardzo dobry",
                            );
                            ui.selectable_value(&mut self.condition, Stan::Dobry, "dobry");
                            ui.selectable_value(
                                &mut self.condition,
                                Stan::Dostateczny,
                                "dostateczny",
                            );
                        });
                });

                ui.horizontal(|ui| {
                    ui.label("  – okładka:");
                    ComboBox::from_id_source("okladka_combo")
                        .selected_text(self.okladka_stan.as_str())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.okladka_stan,
                                OkladkaStan::BezUszkodzen,
                                "bez uszkodzeń",
                            );
                            ui.selectable_value(
                                &mut self.okladka_stan,
                                OkladkaStan::LekkoZagieteRogi,
                                "lekko zagięte rogi",
                            );
                            ui.selectable_value(
                                &mut self.okladka_stan,
                                OkladkaStan::Przetarcia,
                                "przetarcia",
                            );
                        });
                });

                ui.horizontal(|ui| {
                    ui.label("  – grzbiet:");
                    ComboBox::from_id_source("grzbiet_combo")
                        .selected_text(self.grzbiet_stan.as_str())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.grzbiet_stan, GrzbietStan::Caly, "cały");
                            ui.selectable_value(
                                &mut self.grzbiet_stan,
                                GrzbietStan::LekkoPekniety,
                                "lekko pęknięty",
                            );
                        });
                });

                ui.horizontal(|ui| {
                    ui.label("  – brzegi stron:");
                    ComboBox::from_id_source("brzegi_stron_combo")
                        .selected_text(self.brzegi_stron_stan.as_str())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.brzegi_stron_stan,
                                BrzegiStronStan::Czyste,
                                "czyste",
                            );
                            ui.selectable_value(
                                &mut self.brzegi_stron_stan,
                                BrzegiStronStan::DrobnePrzybrudzenia,
                                "drobne przybrudzenia",
                            );
                        });
                });

                ui.horizontal(|ui| {
                    ui.label("  – wnętrze:");
                    ComboBox::from_id_source("wnetrze_combo")
                        .selected_text(self.wnetrze_stan.as_str())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.wnetrze_stan,
                                WnetrzeStan::BrakNotatek,
                                "brak notatek",
                            );
                            ui.selectable_value(
                                &mut self.wnetrze_stan,
                                WnetrzeStan::PojedynczeOlowkiem,
                                "pojedyncze ołówkiem",
                            );
                            ui.selectable_value(
                                &mut self.wnetrze_stan,
                                WnetrzeStan::WielePodkreslen,
                                "wiele podkreśleń",
                            );
                        });
                    if self.wnetrze_stan == WnetrzeStan::WielePodkreslen {
                        ui.label("czym:");
                        ui.add(TextEdit::singleline(&mut self.wnetrze_czym));
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("  – pieczątki/podpisy:");
                    ComboBox::from_id_source("pieczatki_combo")
                        .selected_text(self.pieczatki_podpisy_stan.as_str())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.pieczatki_podpisy_stan,
                                PieczatkiPodpisyStan::Brak,
                                "brak",
                            );
                            ui.selectable_value(
                                &mut self.pieczatki_podpisy_stan,
                                PieczatkiPodpisyStan::Jest,
                                "jest",
                            );
                        });
                    if self.pieczatki_podpisy_stan == PieczatkiPodpisyStan::Jest {
                        ui.label("gdzie:");
                        ui.add(TextEdit::singleline(&mut self.pieczatki_podpisy_gdzie));
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("  – strony brakujące/luźne:");
                    ComboBox::from_id_source("strony_brakujace_combo")
                        .selected_text(self.strony_brakujace_luzne_stan.as_str())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.strony_brakujace_luzne_stan,
                                StronyBrakujaceLuzneStan::Nie,
                                "nie",
                            );
                            ui.selectable_value(
                                &mut self.strony_brakujace_luzne_stan,
                                StronyBrakujaceLuzneStan::Tak,
                                "tak",
                            );
                        });
                    if self.strony_brakujace_luzne_stan == StronyBrakujaceLuzneStan::Tak {
                        ui.label("które:");
                        ui.add(TextEdit::singleline(&mut self.strony_brakujace_luzne_ktore));
                    }
                });

                if ui.button("Generuj opis").clicked() {
                    self.generated_description = self.generate_description();
                }

                ui.separator();
                ui.add(
                    TextEdit::multiline(&mut self.generated_description)
                        .desired_rows(10)
                        .desired_width(f32::INFINITY),
                );
            });
        });
    }
}

fn fetch_book_data(isbn: &str) -> Result<Onix, reqwest::Error> {
    let url = format!("https://e-isbn.pl/IsbnWeb/api.xml?isbn={}", isbn);
    let response = reqwest::blocking::get(&url)?.text()?;
    let onix: Onix = from_str(&response).unwrap_or_default();
    Ok(onix)
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Generator Opisów",
        options,
        Box::new(|_cc| Ok(Box::<MyApp>::default())),
    )
}
