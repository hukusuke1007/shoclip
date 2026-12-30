----------------------------- MODULE Recording -----------------------------
\* 録画の開始と停止。crates/shoclip-core/src/session.rs と対応させる。
\*
\* 範囲を選ぶのは1つずつで、撮り始めた後は、いくつでも並んで進む。撮る側（capture.rs）は別のスレッドで動き、
\* 撮り始めと書き終わりの知らせは遅れて、順不同に届く。その間に利用者が何度押しても、録画が止まらないまま
\* 残ったり、2回保存されたり、ほかの録画を巻き込んだりしないことを確かめる。
EXTENDS Naturals, FiniteSets

CONSTANTS
  Takes,          \* 録画の回数の上限
  RemembersStop,  \* 撮り始めを待つ間に押した停止を覚えておくか
  ChecksId        \* 知らせが、どの録画のものかを確かめるか。確かめなければ、最後に始めたものとみなす

VARIABLES
  selecting, \* 範囲を選んでいるか
  last,      \* 最後に始めた録画の番号
  phase,     \* 画面の側の、録画ごとの状態
  asked,     \* 止めるよう、利用者が頼んだか
  engine,    \* 撮る側の、録画ごとの状態
  notices,   \* 届く途中の知らせ
  stored     \* 録画ごとの、保存した回数

vars == <<selecting, last, phase, asked, engine, notices, stored>>

Ids == 1..Takes
Alive == {"starting", "running", "closing"}
Taking == {"starting", "recording", "stopping"}
Of(notice) == IF ChecksId THEN notice.id ELSE last

TypeOK ==
  /\ selecting \in BOOLEAN
  /\ last \in 0..Takes
  /\ phase \in [Ids -> {"none", "starting", "recording", "stopping", "storing", "done"}]
  /\ asked \in [Ids -> BOOLEAN]
  /\ engine \in [Ids -> {"none", "starting", "running", "closing", "ended"}]
  /\ notices \subseteq [kind : {"started", "ended", "stored"}, id : Ids]
  /\ stored \in [Ids -> 0..3]

Init ==
  /\ selecting = FALSE
  /\ last = 0
  /\ phase = [i \in Ids |-> "none"]
  /\ asked = [i \in Ids |-> FALSE]
  /\ engine = [i \in Ids |-> "none"]
  /\ notices = {}
  /\ stored = [i \in Ids |-> 0]

----------------------------------------------------------------------------
\* 利用者の操作

\* ほかの録画や保存を待たずに、次を選べる。
Select ==
  /\ ~selecting
  /\ last < Takes
  /\ selecting' = TRUE
  /\ UNCHANGED <<last, phase, asked, engine, notices, stored>>

Cancel ==
  /\ selecting
  /\ selecting' = FALSE
  /\ UNCHANGED <<last, phase, asked, engine, notices, stored>>

Begin ==
  /\ last < Takes
  /\ last' = last + 1
  /\ phase' = [phase EXCEPT ![last + 1] = "starting"]
  /\ engine' = [engine EXCEPT ![last + 1] = "starting"]
  /\ UNCHANGED <<asked, notices, stored>>

Release == selecting /\ selecting' = FALSE /\ Begin

\* エージェントが、範囲を決めて録画を頼む。利用者が選んでいる途中なら断る。
AskedByAgent == ~selecting /\ UNCHANGED selecting /\ Begin

\* スクリーンショット。録画を挟まず、保存に進む。撮れなくても、同じ知らせが届く。
ReleaseImage ==
  /\ selecting
  /\ last < Takes
  /\ selecting' = FALSE
  /\ last' = last + 1
  /\ phase' = [phase EXCEPT ![last + 1] = "storing"]
  /\ notices' = notices \cup {[kind |-> "stored", id |-> last + 1]}
  /\ stored' = [stored EXCEPT ![last + 1] = @ + 1]
  /\ UNCHANGED <<asked, engine>>

\* 撮る側に止めるよう頼む。もう終わっていれば、何も起きない。
Close(i) == engine' = [engine EXCEPT ![i] = IF @ \in Alive THEN "closing" ELSE @]

Stop(i) ==
  /\ asked' = [asked EXCEPT ![i] = TRUE]
  /\ \/ /\ phase[i] = "starting"
        /\ UNCHANGED <<phase, engine>>
     \/ /\ phase[i] = "recording"
        /\ phase' = [phase EXCEPT ![i] = "stopping"]
        /\ Close(i)
  /\ UNCHANGED <<selecting, last, notices, stored>>

----------------------------------------------------------------------------
\* 撮る側

FirstFrame(i) ==
  /\ engine[i] = "starting"
  /\ engine' = [engine EXCEPT ![i] = "running"]
  /\ notices' = notices \cup {[kind |-> "started", id |-> i]}
  /\ UNCHANGED <<selecting, last, phase, asked, stored>>

\* 頼まれて閉じる。始まらない、ディスプレイが抜けた、時間切れなどでも、ここに来る。
End(i) ==
  /\ engine[i] \in Alive
  /\ engine' = [engine EXCEPT ![i] = "ended"]
  /\ notices' = notices \cup {[kind |-> "ended", id |-> i]}
  /\ UNCHANGED <<selecting, last, phase, asked, stored>>

----------------------------------------------------------------------------
\* 知らせが届く

Started(notice) ==
  LET i == Of(notice) IN
  /\ notice.kind = "started"
  /\ notices' = notices \ {notice}
  /\ IF phase[i] = "starting"
     THEN IF asked[i] /\ RemembersStop
          THEN phase' = [phase EXCEPT ![i] = "stopping"] /\ Close(i)
          ELSE phase' = [phase EXCEPT ![i] = "recording"] /\ UNCHANGED engine
     ELSE UNCHANGED <<phase, engine>>
  /\ UNCHANGED <<selecting, last, asked, stored>>

Ended(notice) ==
  LET i == Of(notice) IN
  /\ notice.kind = "ended"
  /\ IF phase[i] \in Taking
     THEN /\ phase' = [phase EXCEPT ![i] = "storing"]
          /\ stored' = [stored EXCEPT ![i] = @ + 1]
          /\ notices' = (notices \ {notice}) \cup {[kind |-> "stored", id |-> i]}
     ELSE /\ notices' = notices \ {notice}
          /\ UNCHANGED <<phase, stored>>
  /\ UNCHANGED <<selecting, last, asked, engine>>

Stored(notice) ==
  LET i == Of(notice) IN
  /\ notice.kind = "stored"
  /\ notices' = notices \ {notice}
  /\ phase' = IF phase[i] = "storing" THEN [phase EXCEPT ![i] = "done"] ELSE phase
  /\ UNCHANGED <<selecting, last, asked, engine, stored>>

Arrive(notice) == Started(notice) \/ Ended(notice) \/ Stored(notice)
Deliver == \E notice \in notices : Arrive(notice)

Next ==
  \/ Select \/ Cancel \/ Release \/ AskedByAgent \/ ReleaseImage
  \/ \E i \in Ids : Stop(i) \/ FirstFrame(i) \/ End(i)
  \/ Deliver

\* 録画は放っておけば続く。止めるよう頼まれたものと、始まらないものは、時間切れがあるので必ず終わる。
Spec ==
  /\ Init /\ [][Next]_vars
  /\ WF_vars(Deliver)
  /\ \A i \in Ids :
       /\ WF_vars(engine[i] = "starting" /\ (FirstFrame(i) \/ End(i)))
       /\ WF_vars(engine[i] = "closing" /\ End(i))

----------------------------------------------------------------------------
\* 撮っている間は、必ずその録画の枠と停止ボタンが出ている。
NeverHidden == \A i \in Ids : engine[i] \in Alive => phase[i] \in Taking

\* 経過時間が進んでいるなら、本当に撮れている。
TimeIsReal == \A i \in Ids : phase[i] = "recording" => engine[i] \in {"running", "ended"}

StoredOnce == \A i \in Ids : stored[i] <= 1

\* 頼んでいない録画は、止めない。
OnlyTheAsked == \A i \in Ids : (engine[i] = "closing" \/ phase[i] = "stopping") => asked[i]

\* 止めたら、保存まで終わる。
StopWorks == \A i \in Ids : asked[i] ~> (phase[i] = "done")

\* 撮れたものは、必ず保存に進む。
NothingLost == \A i \in Ids : (engine[i] = "ended") ~> (stored[i] = 1)
=============================================================================
