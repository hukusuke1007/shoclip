----------------------------- MODULE Recording -----------------------------
\* 録画の開始と停止。crates/shoclip-core/src/session.rs と対応させる。
\*
\* 撮る側（capture.rs）は別のスレッドで動き、撮り始めと書き終わりの知らせは遅れて、順不同に届く。
\* その間に利用者が何度押しても、録画が止まらないまま残ったり、2回保存されたりしないことを確かめる。
EXTENDS Naturals, FiniteSets

CONSTANTS
  Takes,          \* 録画の回数の上限
  RemembersStop,  \* 撮り始めを待つ間に押した停止を覚えておくか
  ChecksId        \* 知らせが、今の録画のものかを確かめるか

VARIABLES
  state,    \* 画面の側の状態
  id,       \* 今の、または最後の録画の番号
  asked,    \* 今の録画を止めるよう、利用者が頼んだか
  engine,   \* 撮る側の、録画ごとの状態
  notices,  \* 届く途中の知らせ
  stored    \* 録画ごとの、保存した回数

vars == <<state, id, asked, engine, notices, stored>>

Ids == 1..Takes
Alive == {"starting", "running", "closing"}
Matches(notice) == ~ChecksId \/ notice.id = id

TypeOK ==
  /\ state \in {"idle", "selecting", "starting", "recording", "stopping", "storing"}
  /\ id \in 0..Takes
  /\ asked \in BOOLEAN
  /\ engine \in [Ids -> {"none", "starting", "running", "closing", "ended"}]
  /\ notices \subseteq [kind : {"started", "ended", "stored"}, id : Ids]
  /\ stored \in [Ids -> 0..3]

Init ==
  /\ state = "idle"
  /\ id = 0
  /\ asked = FALSE
  /\ engine = [i \in Ids |-> "none"]
  /\ notices = {}
  /\ stored = [i \in Ids |-> 0]

----------------------------------------------------------------------------
\* 利用者の操作

Select ==
  /\ state = "idle"
  /\ id < Takes
  /\ state' = "selecting"
  /\ UNCHANGED <<id, asked, engine, notices, stored>>

Cancel ==
  /\ state = "selecting"
  /\ state' = "idle"
  /\ UNCHANGED <<id, asked, engine, notices, stored>>

Begin ==
  /\ state' = "starting"
  /\ id' = id + 1
  /\ asked' = FALSE
  /\ engine' = [engine EXCEPT ![id + 1] = "starting"]
  /\ UNCHANGED <<notices, stored>>

Release == state = "selecting" /\ Begin

\* エージェントが、範囲を決めて録画を頼む。利用者が選んでいる途中や撮っている途中なら断る。
AskedByAgent == state = "idle" /\ id < Takes /\ Begin

\* スクリーンショット。録画を挟まず、保存に進む。撮れなくても、同じ知らせが届く。
ReleaseImage ==
  /\ state = "selecting"
  /\ state' = "storing"
  /\ id' = id + 1
  /\ asked' = FALSE
  /\ notices' = notices \cup {[kind |-> "stored", id |-> id + 1]}
  /\ stored' = [stored EXCEPT ![id + 1] = @ + 1]
  /\ UNCHANGED engine

\* 撮る側に止めるよう頼む。もう終わっていれば、何も起きない。
Close(i) == engine' = [engine EXCEPT ![i] = IF @ \in Alive THEN "closing" ELSE @]

Stop ==
  \/ /\ state = "starting"
     /\ asked' = TRUE
     /\ UNCHANGED <<state, id, engine, notices, stored>>
  \/ /\ state = "recording"
     /\ state' = "stopping"
     /\ asked' = TRUE
     /\ Close(id)
     /\ UNCHANGED <<id, notices, stored>>

----------------------------------------------------------------------------
\* 撮る側

FirstFrame(i) ==
  /\ engine[i] = "starting"
  /\ engine' = [engine EXCEPT ![i] = "running"]
  /\ notices' = notices \cup {[kind |-> "started", id |-> i]}
  /\ UNCHANGED <<state, id, asked, stored>>

\* 頼まれて閉じる。始まらない、ディスプレイが抜けた、時間切れなどでも、ここに来る。
End(i) ==
  /\ engine[i] \in Alive
  /\ engine' = [engine EXCEPT ![i] = "ended"]
  /\ notices' = notices \cup {[kind |-> "ended", id |-> i]}
  /\ UNCHANGED <<state, id, asked, stored>>

----------------------------------------------------------------------------
\* 知らせが届く

Started(notice) ==
  /\ notice.kind = "started"
  /\ notices' = notices \ {notice}
  /\ IF state = "starting" /\ Matches(notice)
     THEN IF asked /\ RemembersStop
          THEN state' = "stopping" /\ Close(id)
          ELSE state' = "recording" /\ UNCHANGED engine
     ELSE UNCHANGED <<state, engine>>
  /\ UNCHANGED <<id, asked, stored>>

Ended(notice) ==
  /\ notice.kind = "ended"
  /\ IF state \in {"starting", "recording", "stopping"} /\ Matches(notice)
     THEN /\ state' = "storing"
          /\ stored' = [stored EXCEPT ![id] = @ + 1]
          /\ notices' = (notices \ {notice}) \cup {[kind |-> "stored", id |-> id]}
     ELSE /\ notices' = notices \ {notice}
          /\ UNCHANGED <<state, stored>>
  /\ UNCHANGED <<id, asked, engine>>

Stored(notice) ==
  /\ notice.kind = "stored"
  /\ notices' = notices \ {notice}
  /\ IF state = "storing" /\ Matches(notice)
     THEN state' = "idle" /\ asked' = FALSE
     ELSE UNCHANGED <<state, asked>>
  /\ UNCHANGED <<id, engine, stored>>

Deliver == \E notice \in notices : Started(notice) \/ Ended(notice) \/ Stored(notice)

Next ==
  \/ Select \/ Cancel \/ Release \/ AskedByAgent \/ ReleaseImage \/ Stop
  \/ \E i \in Ids : FirstFrame(i) \/ End(i)
  \/ Deliver

\* 録画は放っておけば続く。止めるよう頼まれたものと、始まらないものは、時間切れがあるので必ず終わる。
Spec ==
  /\ Init /\ [][Next]_vars
  /\ WF_vars(Deliver)
  /\ \A i \in Ids :
       /\ WF_vars(engine[i] = "starting" /\ (FirstFrame(i) \/ End(i)))
       /\ WF_vars(engine[i] = "closing" /\ End(i))

----------------------------------------------------------------------------
\* 撮っている間は、必ず枠と停止ボタンが出ている。
NeverHidden ==
  \A i \in Ids : engine[i] \in Alive => i = id /\ state \in {"starting", "recording", "stopping"}

\* 経過時間が進んでいるなら、本当に撮れている。
TimeIsReal == state = "recording" => engine[id] \in {"running", "ended"}

StoredOnce == \A i \in Ids : stored[i] <= 1

\* 止めたら、保存が終わって、次を撮れるようになる。
StopWorks == asked ~> (state = "idle")

\* 撮れたものは、必ず保存に進む。
NothingLost == \A i \in Ids : (engine[i] = "ended") ~> (stored[i] = 1)
=============================================================================
