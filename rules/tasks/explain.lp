%% explain.lp
%%
%% Like diagnose.lp, but gives only the explanation with the fewest errors, and
%% also accepts a piece with no errors. With rhythm, diagnose.lp has many answers,
%% because the solver can select an incorrect bar structure and then report it.

#show error/3.

#minimize { 1,P,T,R : error(P,T,R) }.

% Report an incorrect progression only when a correct one is not possible
possibleMove(M) :- stepSize(M).
possibleMove(M) :- leapSize(M).
possibleMove(0).
 :- part(P), choosenNote(P,T,N), choosenNote(P,T+1,N+M),
    incorrectProgression(P,T), possibleMove(M).

 :- part(P), rest(P,T+1), incorrectProgression(P,T).
