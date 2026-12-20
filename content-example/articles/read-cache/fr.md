## Le problème

Les pages publiques relisent les mêmes données à chaque visite.

## La solution

Un cache en mémoire, rangé par public et jamais par personne. Quand une
importation change le contenu, elle l'annonce par `pg_notify` et le serveur
oublie ce qu'il gardait.
