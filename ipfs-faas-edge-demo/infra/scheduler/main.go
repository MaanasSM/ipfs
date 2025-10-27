package main

import (
	"context"
	"encoding/json"
	"fmt"
	"log"
	"net/http"
	// "os"
	"time"

	"github.com/gorilla/mux"
	"github.com/libp2p/go-libp2p"
	"github.com/libp2p/go-libp2p/core/host"
	// "github.com/libp2p/go-libp2p/core/peer"
	pubsub "github.com/libp2p/go-libp2p-pubsub"
)

type Scheduler struct {
	host   host.Host
	pubsub *pubsub.PubSub
	ctx    context.Context
}

type FunctionCall struct {
	ID       string `json:"id"`
	FuncCID  string `json:"func_cid"`
	InputCID string `json:"input_cid"`
	Price    int    `json:"price"`
}

type WorkerBid struct {
	WorkerID string `json:"worker_id"`
	CallID   string `json:"call_id"`
	Price    int    `json:"price"`
}

func NewScheduler(ctx context.Context) (*Scheduler, error) {
	// Create libp2p host
	h, err := libp2p.New(
		libp2p.ListenAddrStrings("/ip4/0.0.0.0/tcp/0"),
	)
	if err != nil {
		return nil, err
	}

	// Create pubsub
	ps, err := pubsub.NewGossipSub(ctx, h)
	if err != nil {
		return nil, err
	}

	return &Scheduler{
		host:   h,
		pubsub: ps,
		ctx:    ctx,
	}, nil
}

func (s *Scheduler) Start() error {
	// Subscribe to worker bids
	bidTopic, err := s.pubsub.Join("func/bids")
	if err != nil {
		return err
	}

	bidSub, err := bidTopic.Subscribe()
	if err != nil {
		return err
	}

	// Handle incoming bids
	go s.handleBids(bidSub)

	// Start HTTP API
	return s.startAPI()
}

func (s *Scheduler) handleBids(sub *pubsub.Subscription) {
	for {
		msg, err := sub.Next(s.ctx)
		if err != nil {
			log.Printf("Error receiving bid: %v", err)
			continue
		}

		var bid WorkerBid
		if err := json.Unmarshal(msg.Data, &bid); err != nil {
			log.Printf("Error unmarshaling bid: %v", err)
			continue
		}

		log.Printf("Received bid from worker %s for call %s at price %d", 
			bid.WorkerID, bid.CallID, bid.Price)
	}
}

func (s *Scheduler) startAPI() error {
	r := mux.NewRouter()
	r.HandleFunc("/invoke", s.handleInvoke).Methods("POST")
	r.HandleFunc("/status", s.handleStatus).Methods("GET")

	log.Println("Scheduler API listening on :8080")
	return http.ListenAndServe(":8080", r)
}

func (s *Scheduler) handleInvoke(w http.ResponseWriter, r *http.Request) {
	var call FunctionCall
	if err := json.NewDecoder(r.Body).Decode(&call); err != nil {
		http.Error(w, err.Error(), http.StatusBadRequest)
		return
	}

	// Generate unique call ID
	call.ID = fmt.Sprintf("call_%d", time.Now().Unix())

	// Publish function call to workers
	callTopic, err := s.pubsub.Join("func/calls")
	if err != nil {
		http.Error(w, err.Error(), http.StatusInternalServerError)
		return
	}

	callData, _ := json.Marshal(call)
	if err := callTopic.Publish(s.ctx, callData); err != nil {
		http.Error(w, err.Error(), http.StatusInternalServerError)
		return
	}

	w.Header().Set("Content-Type", "application/json")
	json.NewEncoder(w).Encode(map[string]string{
		"call_id": call.ID,
		"status":  "submitted",
	})
}

func (s *Scheduler) handleStatus(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Content-Type", "application/json")
	json.NewEncoder(w).Encode(map[string]interface{}{
		"status": "running",
		"peers":  len(s.host.Network().Peers()),
	})
}

func main() {
	ctx := context.Background()
	scheduler, err := NewScheduler(ctx)
	if err != nil {
		log.Fatal(err)
	}

	log.Printf("Scheduler starting with peer ID: %s", scheduler.host.ID())
	if err := scheduler.Start(); err != nil {
		log.Fatal(err)
	}
}
