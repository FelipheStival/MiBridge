//! Detalhes de um treino (arquivo de tipo 1, detalhe 0), no layout da versão 2, que o Redmi Watch
//! 5 Lite usa no treino livre. Baseado em `WorkoutDetailsParser.java` (caso `version == 2`):
//! o byte 0xC0, e então um ou mais trechos, cada um com um cabeçalho de 9 bytes (quantidade de
//! registros, início em segundos Unix e uma fase) e registros de 2 bytes `[batimentos][calorias]`,
//! um por segundo. O layout foi conferido com um arquivo real: os trechos fecham exatamente com
//! o fim do arquivo. Outras versões e esportes têm outros layouts e não são lidos.
//!
//! O resumo (detalhe 1, versão 8) traz o que os detalhes não têm: duração, calorias, o resumo
//! dos batimentos e o código do esporte (`XIAOMI_WORKOUT_TYPE` do Gadgetbridge).

/// Um treino lido do arquivo de detalhes.
#[derive(Debug, Clone, PartialEq)]
pub struct Workout {
    /// Início do primeiro trecho, em segundos Unix.
    pub start: u32,
    /// Fim do último trecho (início mais a quantidade de registros).
    pub end: u32,
    /// Esporte (subtipo do id do arquivo): 8 é o treino livre.
    pub sport: u8,
    /// Batimentos de cada segundo, trecho após trecho; 0 é "sem leitura".
    pub heart: Vec<u8>,
}

/// `file` é o arquivo inteiro: id, preenchimento, conteúdo e CRC.
pub fn parse_details(file: &[u8]) -> Option<Workout> {
    const HEADER: usize = 9;
    // id de 7 bytes (versão no 5, tipo no 6), 1 de preenchimento, assinatura, trechos, CRC
    let id_type = *file.get(6)?;
    let is_workout_details = id_type >> 7 == 1 && id_type & 3 == 0;
    if file.len() < 8 + 1 + HEADER + 4 || file[5] != 2 || !is_workout_details || file[8] != 0xc0 {
        return None;
    }
    let end = file.len() - 4;
    let (mut at, mut heart, mut first, mut last) = (9, Vec::new(), None, 0u32);
    while at < end {
        let header = file.get(at..at + HEADER).filter(|_| at + HEADER <= end)?;
        let count = u32::from_le_bytes([header[0], header[1], header[2], header[3]]) as usize;
        let start = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
        let records = file.get(at + HEADER..at + HEADER + count * 2).filter(|_| at + HEADER + count * 2 <= end)?;
        heart.extend(records.chunks_exact(2).map(|record| record[0]));
        first.get_or_insert(start);
        last = start.checked_add(u32::try_from(count).ok()?)?;
        at += HEADER + count * 2;
    }
    (!heart.is_empty()).then(|| Workout { start: first.unwrap_or_default(), end: last, sport: (id_type & 0x7f) >> 2, heart })
}

/// O resumo de um treino livre.
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub start: u32,
    pub end: u32,
    /// Esporte do id do arquivo (8, treino livre), como em `Workout`.
    pub sport: u8,
    /// O esporte que o relógio gravou, na tabela do Gadgetbridge (`XiaomiWorkoutType`): 900 é
    /// xadrez, 901 damas, e assim por diante.
    pub sport_code: u16,
    pub active_seconds: u32,
    pub calories: u16,
    pub calories_total: u16,
    pub heart_avg: u8,
    pub heart_max: u8,
    pub heart_min: u8,
}

/// `file` é o arquivo inteiro. Só a versão 8 do treino livre, conferida com um arquivo real em
/// que a duração e os batimentos bateram com o arquivo de detalhes do mesmo treino.
pub fn parse_summary(file: &[u8]) -> Option<Summary> {
    // id (7), preenchimento (1), cabeçalho de validade (6) e os campos, na ordem de
    // `getFreestyleParser`: início, fim, segundos ativos, calorias, batimentos médio, máximo e
    // mínimo, 6 desconhecidos, efeito aeróbico (float), 2 desconhecidos, recuperação (u16),
    // 5 zonas (u32), calorias totais (u16), 4 desconhecidos, efeito anaeróbico (float), 1
    // desconhecido e o código do esporte (u16)
    const START: usize = 14;
    const TYPE: usize = 76;
    let id_type = *file.get(6)?;
    if file.len() < TYPE + 2 + 4 || file[5] != 8 || id_type >> 7 != 1 || id_type & 3 != 1 {
        return None;
    }
    let u32_at = |at: usize| u32::from_le_bytes([file[at], file[at + 1], file[at + 2], file[at + 3]]);
    let u16_at = |at: usize| u16::from_le_bytes([file[at], file[at + 1]]);
    let (start, end) = (u32_at(START), u32_at(START + 4));
    (end >= start).then(|| Summary {
        start,
        end,
        sport: (id_type & 0x7f) >> 2,
        sport_code: u16_at(TYPE),
        active_seconds: u32_at(START + 8),
        calories: u16_at(START + 12),
        calories_total: u16_at(65),
        heart_avg: file[START + 14],
        heart_max: file[START + 15],
        heart_min: file[START + 16],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: u32 = 1_796_156_022;

    /// Um trecho: cabeçalho e registros `[batimentos, calorias]`.
    fn segment(start: u32, records: &[(u8, u8)]) -> Vec<u8> {
        let mut out = (records.len() as u32).to_le_bytes().to_vec();
        out.extend(start.to_le_bytes());
        out.push(0x7f);
        out.extend(records.iter().flat_map(|&(hr, kcal)| [hr, kcal]));
        out
    }

    /// Treino livre (tipo 0b1_01000_00), versão 2.
    fn file(segments: &[Vec<u8>]) -> Vec<u8> {
        let mut data = START.to_le_bytes().to_vec();
        data.extend([0xf4, 2, 0b1_01000_00, 0, 0xc0]);
        data.extend(segments.concat());
        data.extend([0; 4]);
        data
    }

    #[test]
    fn reads_the_heart_rate_of_each_second() {
        // os primeiros segundos sem leitura, como no arquivo real
        let records = [(0, 0), (0, 0), (84, 0), (83, 0), (99, 1), (85, 0)];
        let workout = parse_details(&file(&[segment(START, &records)])).unwrap();
        assert_eq!(workout, Workout { start: START, end: START + 6, sport: 8, heart: vec![0, 0, 84, 83, 99, 85] });
    }

    #[test]
    fn joins_the_segments_of_a_workout_that_was_paused() {
        let first = segment(START, &[(80, 0), (81, 0)]);
        let second = segment(START + 600, &[(120, 0), (121, 1), (122, 0)]);
        let workout = parse_details(&file(&[first, second])).unwrap();
        assert_eq!((workout.start, workout.end), (START, START + 603));
        assert_eq!(workout.heart, [80, 81, 120, 121, 122]);
    }

    #[test]
    fn refuses_what_it_does_not_know_how_to_read() {
        let good = file(&[segment(START, &[(80, 0), (81, 0)])]);
        assert!(parse_details(&good).is_some());
        // another version, a daily file (kind 0), the summary (detail 1) and another signature
        for (at, value) in [(5, 3), (6, 0b0_01000_00), (6, 0b1_01000_01), (8, 0xff)] {
            let mut other = good.clone();
            other[at] = value;
            assert_eq!(parse_details(&other), None, "byte {at} = {value:#x}");
        }
        // cut short, with more records than there are bytes, empty, or too small
        assert_eq!(parse_details(&good[..good.len() - 3]), None);
        let mut lying = good.clone();
        lying[9] = 200;
        assert_eq!(parse_details(&lying), None);
        assert_eq!(parse_details(&file(&[segment(START, &[])])), None);
        assert_eq!(parse_details(&file(&[])), None);
        assert_eq!(parse_details(&[]), None);
    }

    /// O resumo de um treino livre na versão 8, com os campos nos lugares do layout.
    fn summary_file() -> Vec<u8> {
        let mut data = START.to_le_bytes().to_vec();
        data.extend([0xf4, 8, 0b1_01000_01, 0]);
        data.extend([0xfe, 0, 0x7e, 0x26, 0x40, 0]);
        data.extend(START.to_le_bytes());
        data.extend((START + 61).to_le_bytes());
        data.extend(61u32.to_le_bytes());
        data.extend(3u16.to_le_bytes());
        data.extend([89, 99, 80]);
        data.resize(65, 0);
        data.extend(4u16.to_le_bytes());
        data.resize(76, 0);
        data.extend(901u16.to_le_bytes());
        data.resize(105, 0);
        data.extend([0; 4]);
        data
    }

    #[test]
    fn reads_the_summary_of_a_workout() {
        assert_eq!(
            parse_summary(&summary_file()),
            Some(Summary {
                start: START,
                end: START + 61,
                sport: 8,
                sport_code: 901,
                active_seconds: 61,
                calories: 3,
                calories_total: 4,
                heart_avg: 89,
                heart_max: 99,
                heart_min: 80,
            })
        );
    }

    #[test]
    fn refuses_a_summary_it_does_not_know_how_to_read() {
        for (at, value) in [(5, 7), (6, 0b0_01000_01), (6, 0b1_01000_00)] {
            let mut other = summary_file();
            other[at] = value;
            assert_eq!(parse_summary(&other), None, "byte {at} = {value:#x}");
        }
        // the end before the start, and too short
        let mut backwards = summary_file();
        backwards[18..22].copy_from_slice(&(START - 1).to_le_bytes());
        assert_eq!(parse_summary(&backwards), None);
        assert_eq!(parse_summary(&summary_file()[..60]), None);
        assert_eq!(parse_summary(&[]), None);
    }
}
