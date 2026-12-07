# language: fr
Fonctionnalité: Virement entre deux comptes
  Afin de déplacer de l'argent
  En tant que titulaire de comptes
  Je veux virer un montant d'un compte vers un autre sans jamais passer en négatif

  @id:VIR-001
  Scénario: Virement accepté
    Soit un compte A avec un solde de 100
    Et un compte B avec un solde de 0
    Quand je vire 40 de A vers B
    Alors le virement est accepté
    Et le solde de A est 60
    Et le solde de B est 40

  @id:VIR-002
  Scénario: Virement refusé pour solde insuffisant
    Soit un compte A avec un solde de 10
    Et un compte B avec un solde de 0
    Quand je vire 40 de A vers B
    Alors le virement est refusé car il manque 30
    Et le solde de A est 10

  @id:VIR-003
  Scénario: Virement vers le même compte refusé
    Soit un compte A avec un solde de 100
    Quand je vire 10 de A vers A
    Alors le virement est refusé car le compte est le même
