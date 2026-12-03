/**
 * A categoria de um arquivo de treino: o subtipo no id do arquivo (5 bits). Os membros e os
 * valores são os de `XiaomiActivityFileId.Subtype` do Gadgetbridge. Vários esportes (como xadrez
 * e damas) caem em `Freestyle`: o esporte exato vem do resumo, em `WorkoutType`.
 */
export enum WorkoutCategory {
  OutdoorRunning = 0x01,
  WalkingV1 = 0x02,
  Treadmill = 0x03,
  OutdoorCyclingV2 = 0x06,
  IndoorCycling = 0x07,
  Freestyle = 0x08,
  PoolSwimming = 0x09,
  Elliptical = 0x0b,
  Rowing = 0x0d,
  JumpRoping = 0x0e,
  Hiit = 0x10,
  OutdoorWalkingV2 = 0x16,
  OutdoorCycling = 0x17,
}
